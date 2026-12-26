use anyhow::{Result, anyhow};
use collections::{HashMap, HashSet};
use credentials_provider::CredentialsProvider;
use db::kvp::KeyValueStore;
use fs::Fs;
use futures::{
    FutureExt, StreamExt,
    future::{self, BoxFuture},
};
use futures::{Stream, TryFutureExt, stream};
use gpui::{App, AsyncApp, Context, Entity, Task, TaskExt};
use http_client::{CustomHeaders, HttpClient};
use language_model::{
    ApiKeyState, AuthenticateError, DisabledReason, EnvVar, IconOrSvg, InlineDescription,
    LanguageModel, LanguageModelClient, LanguageModelCompletionError, LanguageModelCompletionEvent,
    LanguageModelCompletionStream, LanguageModelEffortLevel, LanguageModelId, LanguageModelName,
    LanguageModelProvider, LanguageModelProviderId, LanguageModelProviderName,
    LanguageModelProviderState, LanguageModelRequest, LanguageModelRequestTool,
    LanguageModelToolUse, LanguageModelToolUseId, MessageContent, ModelRateLimiters,
    ProviderErrorCategory, ProviderSettingsView, Role, StopReason, SubPageProviderSettings,
    TokenUsage, env_var, unavailable_error,
};
use menu;
use ollama::{
    ChatMessage, ChatOptions, ChatRequest, ChatResponseDelta, MIN_AUTOMATIC_CONTEXT,
    OLLAMA_API_URL, OllamaFunctionCall, OllamaFunctionTool, OllamaToolCall, ThinkingValue,
    get_models, show_model, stream_chat_completion, unload_model,
};
use serde::{Deserialize, Serialize};
pub use settings::OllamaAvailableModel as AvailableModel;
use settings::{Settings, SettingsStore, update_settings_file};
use std::pin::Pin;
use std::sync::{Arc, LazyLock, Mutex};
use ui::{
    ButtonLike, ButtonLink, ConfiguredApiCard, Divider, List, ListBulletItem, Tooltip, prelude::*,
};
use ui_input::InputField;
use util::ResultExt;

use crate::AllLanguageModelSettings;

const OLLAMA_DOWNLOAD_URL: &str = "https://ollama.com/download";
const OLLAMA_LIBRARY_URL: &str = "https://ollama.com/library";
const OLLAMA_SITE: &str = "https://ollama.com/";

pub const PROVIDER_ID: LanguageModelProviderId = LanguageModelProviderId::new("ollama");
const PROVIDER_NAME: LanguageModelProviderName = LanguageModelProviderName::new("Ollama");

const API_KEY_ENV_VAR_NAME: &str = "OLLAMA_API_KEY";
static API_KEY_ENV_VAR: LazyLock<EnvVar> = env_var!(API_KEY_ENV_VAR_NAME);

/// Key-value namespace for the context sizes that loaded after a model ran out
/// of memory with a larger one, so a small GPU pays for the failed tries once.
const CONTEXT_WINDOWS_NAMESPACE: &str = "ollama_context_windows";

#[derive(Serialize, Deserialize)]
struct SavedContextWindow {
    /// A re-pulled or rebuilt model gets a new digest, which discards the entry.
    digest: String,
    num_ctx: u64,
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct OllamaSettings {
    pub api_url: String,
    pub auto_discover: bool,
    pub available_models: Vec<AvailableModel>,
    pub context_window: Option<u64>,
    pub custom_headers: CustomHeaders,
}

pub struct OllamaLanguageModelProvider {
    http_client: Arc<dyn HttpClient>,
    state: Entity<State>,
    request_limiters: ModelRateLimiters,
}

pub struct State {
    api_key_state: ApiKeyState,
    credentials_provider: Arc<dyn CredentialsProvider>,
    http_client: Arc<dyn HttpClient>,
    fetched_models: Vec<ollama::Model>,
    fetch_model_task: Option<Task<()>>,
    last_fetch_models_error: Option<String>,
    /// Models Codebreu has sent requests to and is responsible for unloading.
    /// Those with a `keep_alive` in the settings are left to Ollama.
    loaded_models: HashSet<String>,
    /// Lowered context sizes by model name. Shared with request futures, which
    /// lower them when a model runs out of memory.
    context_windows: Arc<Mutex<HashMap<String, u64>>>,
}

impl State {
    fn is_authenticated(&self) -> bool {
        !self.fetched_models.is_empty()
    }

    fn set_api_key(&mut self, api_key: Option<String>, cx: &mut Context<Self>) -> Task<Result<()>> {
        let credentials_provider = self.credentials_provider.clone();
        let api_url = OllamaLanguageModelProvider::api_url(cx);
        let task = self.api_key_state.store(
            api_url,
            api_key,
            |this| &mut this.api_key_state,
            credentials_provider,
            cx,
        );

        self.fetched_models.clear();
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.restart_fetch_models_task(cx))
                .ok();
            result
        })
    }

    fn authenticate(&mut self, cx: &mut Context<Self>) -> Task<Result<(), AuthenticateError>> {
        let credentials_provider = self.credentials_provider.clone();
        let api_url = OllamaLanguageModelProvider::api_url(cx);
        let task = self.api_key_state.load_if_needed(
            api_url,
            |this| &mut this.api_key_state,
            credentials_provider,
            cx,
        );

        // Always try to fetch models - if no API key is needed (local Ollama), it will work
        // If API key is needed and provided, it will work
        // If API key is needed and not provided, it will fail gracefully
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| this.restart_fetch_models_task(cx))
                .ok();
            result
        })
    }

    fn fetch_models(&mut self, cx: &mut Context<Self>) -> Task<Result<()>> {
        let http_client = Arc::clone(&self.http_client);
        let settings = OllamaLanguageModelProvider::settings(cx);
        let api_url = OllamaLanguageModelProvider::api_url(cx);
        let api_key = self.api_key_state.key(&api_url);
        let extra_headers = settings.custom_headers.clone();

        // As a proxy for the server being "authenticated", we'll check if its up by fetching the models
        cx.spawn(async move |this, cx| {
            let models = get_models(
                http_client.as_ref(),
                &api_url,
                api_key.as_deref(),
                &extra_headers,
            )
            .await?;

            let tasks = models
                .into_iter()
                // Since there is no metadata from the Ollama API
                // indicating which models are embedding models,
                // simply filter out models with "-embed" in their name
                .filter(|model| !model.name.contains("-embed"))
                .map(|model| {
                    let http_client = Arc::clone(&http_client);
                    let api_url = api_url.clone();
                    let api_key = api_key.clone();
                    let extra_headers = extra_headers.clone();
                    async move {
                        let name = model.name.as_str();

                        show_model(
                            http_client.as_ref(),
                            &api_url,
                            api_key.as_deref(),
                            name,
                            &extra_headers,
                        )
                        .await
                        .map_or_else(
                            |error| {
                                ollama::Model::new_disabled(
                                    name,
                                    format!("Failed to fetch model from API: {error}",),
                                )
                            },
                            |show| {
                                let max_tokens = show.context_window();
                                ollama::Model {
                                    automatic_context: show.num_ctx.is_none(),
                                    digest: Some(model.digest.clone()),
                                    ..ollama::Model::new(
                                        name,
                                        max_tokens,
                                        Some(show.supports_tools()),
                                        Some(show.supports_vision()),
                                        Some(show.supports_thinking()),
                                        show.thinking,
                                    )
                                }
                            },
                        )
                    }
                });

            // Rate-limit capability fetches
            // since there is an arbitrary number of models available
            let mut ollama_models: Vec<_> = futures::stream::iter(tasks)
                .buffer_unordered(5)
                .collect()
                .await;

            ollama_models.sort_by(|a, b| a.name.cmp(&b.name));

            this.update(cx, |this, cx| {
                this.load_context_windows(&ollama_models, cx);
                this.fetched_models = ollama_models;
                cx.notify();
            })
        })
    }

    fn load_context_windows(&mut self, models: &[ollama::Model], cx: &mut Context<Self>) {
        let store = KeyValueStore::global(cx);
        let mut context_windows = self
            .context_windows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        context_windows.clear();
        for model in models {
            let Some(saved) = store
                .scoped(CONTEXT_WINDOWS_NAMESPACE)
                .read(&model.name)
                .log_err()
                .flatten()
                .and_then(|json| serde_json::from_str::<SavedContextWindow>(&json).log_err())
            else {
                continue;
            };
            if model.digest.as_ref() == Some(&saved.digest) {
                context_windows.insert(model.name.clone(), saved.num_ctx);
            } else {
                let store = store.clone();
                let name = model.name.clone();
                cx.background_spawn(async move {
                    store.scoped(CONTEXT_WINDOWS_NAMESPACE).delete(name).await
                })
                .detach_and_log_err(cx);
            }
        }
    }

    fn unload_models(
        &mut self,
        in_use: &[LanguageModel],
        cx: &App,
    ) -> impl Future<Output = ()> + Send + use<> {
        let http_client = self.http_client.clone();
        let api_url = OllamaLanguageModelProvider::api_url(cx);
        let api_key = self.api_key_state.key(&api_url);
        let extra_headers = OllamaLanguageModelProvider::settings(cx)
            .custom_headers
            .clone();
        let unused_models = self
            .loaded_models
            .extract_if(|name| {
                !in_use.iter().any(|model| {
                    model.provider_id == PROVIDER_ID && model.id.0.as_ref() == name.as_str()
                })
            })
            .collect::<Vec<_>>();

        async move {
            future::join_all(unused_models.iter().map(|name| async {
                unload_model(
                    http_client.as_ref(),
                    &api_url,
                    api_key.as_deref(),
                    name,
                    &extra_headers,
                )
                .await
                .log_err();
            }))
            .await;
        }
    }

    fn restart_fetch_models_task(&mut self, cx: &mut Context<Self>) {
        let fetch_task = self.fetch_models(cx);
        let task = cx.spawn(async move |this, cx| {
            let result = fetch_task.await;
            this.update(cx, |this, _cx| {
                this.last_fetch_models_error =
                    result.as_ref().err().map(|error| format!("{error:#}"));
            })
            .ok();
            result.log_err();
        });
        self.fetch_model_task.replace(task);
    }
}

/// The context size set for every Ollama model, or `None` when it is automatic.
pub fn context_window(cx: &App) -> Option<u64> {
    OllamaLanguageModelProvider::settings(cx).context_window
}

/// Saves the context size for every Ollama model. `None` makes it automatic.
pub fn set_context_window(context_window: Option<u64>, cx: &App) {
    let fs = <dyn Fs>::global(cx);
    update_settings_file(fs, cx, move |settings, _| {
        if context_window.is_some() {
            settings
                .language_models
                .get_or_insert_default()
                .ollama
                .get_or_insert_default()
                .context_window = context_window;
        } else if let Some(ollama) = settings
            .language_models
            .as_mut()
            .and_then(|models| models.ollama.as_mut())
        {
            ollama.context_window = None;
        }
    });
}

impl OllamaLanguageModelProvider {
    pub fn new(
        http_client: Arc<dyn HttpClient>,
        credentials_provider: Arc<dyn CredentialsProvider>,
        cx: &mut App,
    ) -> Self {
        let this = Self {
            http_client: http_client.clone(),
            state: cx.new(|cx| {
                cx.observe_global::<SettingsStore>({
                    let mut last_settings = OllamaLanguageModelProvider::settings(cx).clone();
                    move |this: &mut State, cx| {
                        let current_settings = OllamaLanguageModelProvider::settings(cx);
                        let settings_changed = current_settings != &last_settings;
                        if settings_changed {
                            let url_changed = last_settings.api_url != current_settings.api_url;
                            last_settings = current_settings.clone();
                            if url_changed {
                                let credentials_provider = this.credentials_provider.clone();
                                let api_url = Self::api_url(cx);
                                this.api_key_state.handle_url_change(
                                    api_url,
                                    |this| &mut this.api_key_state,
                                    credentials_provider,
                                    cx,
                                );
                                this.fetched_models.clear();
                                this.loaded_models.clear();
                                this.authenticate(cx).detach();
                            }
                            cx.notify();
                        }
                    }
                })
                .detach();

                cx.on_app_quit(|this: &mut State, cx| this.unload_models(&[], cx))
                    .detach();

                State {
                    http_client,
                    fetched_models: Default::default(),
                    fetch_model_task: None,
                    last_fetch_models_error: None,
                    loaded_models: HashSet::default(),
                    context_windows: Arc::default(),
                    api_key_state: ApiKeyState::new(Self::api_url(cx), (*API_KEY_ENV_VAR).clone()),
                    credentials_provider,
                }
            }),
            request_limiters: ModelRateLimiters::default(),
        };
        this
    }

    /// Every model this provider offers, keyed by id: the fetched list when
    /// auto-discovery is on, with settings entries merged over it.
    fn ollama_models(&self, cx: &App) -> HashMap<String, ollama::Model> {
        let mut models: HashMap<String, ollama::Model> = HashMap::default();
        let settings = OllamaLanguageModelProvider::settings(cx);

        if settings.auto_discover {
            let state = self.state.read(cx);
            let context_windows = state
                .context_windows
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            for model in state.fetched_models.iter() {
                let mut model = model.clone();
                if let Some(context_window) = settings.context_window {
                    model.max_tokens = context_window;
                    model.automatic_context = false;
                } else if model.automatic_context
                    && let Some(&lowered) = context_windows.get(&model.name)
                {
                    model.max_tokens = model.max_tokens.min(lowered);
                }
                models.insert(model.name.clone(), model);
            }
        }

        merge_settings_into_models(
            &mut models,
            &settings.available_models,
            settings.context_window,
        );

        models
    }

    /// The current configuration of `model`, if this provider still offers it.
    fn config(
        &self,
        model: &LanguageModel,
        cx: &App,
    ) -> Result<ollama::Model, LanguageModelCompletionError> {
        self.ollama_models(cx)
            .remove(model.id.0.as_ref())
            .ok_or_else(|| unavailable_error(model))
    }

    fn to_ollama_request(
        config: &ollama::Model,
        request: LanguageModelRequest,
    ) -> Result<ChatRequest> {
        if request.contains_custom_tool_input() {
            anyhow::bail!("Ollama does not support custom tools");
        }

        let supports_vision = config.supports_vision.unwrap_or(false);
        let think = ollama_thinking_value(config, &request);

        let mut messages = Vec::with_capacity(request.messages.len());

        for mut msg in request.messages.into_iter() {
            let images = if supports_vision {
                msg.content
                    .iter()
                    .filter_map(|content| match content {
                        MessageContent::Image(image) => Some(image.source.to_string()),
                        _ => None,
                    })
                    .collect::<Vec<String>>()
            } else {
                vec![]
            };

            match msg.role {
                Role::User => {
                    for tool_result in msg
                        .content
                        .extract_if(.., |x| matches!(x, MessageContent::ToolResult(..)))
                    {
                        match tool_result {
                            MessageContent::ToolResult(tool_result) => {
                                let images = tool_result
                                    .images()
                                    .map(|image| image.source.to_string())
                                    .collect::<Vec<_>>();
                                messages.push(ChatMessage::Tool {
                                    tool_name: tool_result.tool_name.to_string(),
                                    content: tool_result.text_contents(),
                                    images: if images.is_empty() {
                                        None
                                    } else {
                                        Some(images)
                                    },
                                })
                            }
                            _ => unreachable!("Only tool result should be extracted"),
                        }
                    }
                    if !msg.content.is_empty() {
                        messages.push(ChatMessage::User {
                            content: msg.string_contents(),
                            images: if images.is_empty() {
                                None
                            } else {
                                Some(images)
                            },
                        })
                    }
                }
                Role::Assistant => {
                    let mut text_content = String::new();
                    let mut thinking = None;
                    let mut tool_calls = Vec::new();
                    for content in msg.content.into_iter() {
                        match content {
                            MessageContent::Text(text) => {
                                text_content.push_str(&text);
                            }
                            MessageContent::Thinking { text, .. } if !text.is_empty() => {
                                thinking = Some(text)
                            }
                            MessageContent::ToolUse(tool_use) => {
                                tool_calls.push(OllamaToolCall {
                                    id: tool_use.id.to_string(),
                                    function: OllamaFunctionCall {
                                        name: tool_use.name.to_string(),
                                        arguments: match tool_use.input {
                                            language_model::LanguageModelToolUseInput::Json(
                                                input,
                                            ) => input,
                                            language_model::LanguageModelToolUseInput::Text(_) => {
                                                return Err(anyhow::anyhow!(
                                                    "Ollama does not support custom tool calls"
                                                ));
                                            }
                                        },
                                    },
                                });
                            }
                            _ => (),
                        }
                    }
                    messages.push(ChatMessage::Assistant {
                        content: text_content,
                        tool_calls: Some(tool_calls),
                        images: if images.is_empty() {
                            None
                        } else {
                            Some(images)
                        },
                        thinking,
                    })
                }
                Role::System => messages.push(ChatMessage::System {
                    content: msg.string_contents(),
                }),
            }
        }
        Ok(ChatRequest {
            model: config.name.clone(),
            messages,
            keep_alive: config.keep_alive.clone(),
            stream: true,
            options: Some(ChatOptions {
                num_ctx: Some(config.max_tokens),
                num_predict: request.max_output_tokens.map(isize::try_from).transpose()?,
                // Only send stop tokens if explicitly provided. When empty/None,
                // Ollama will use the model's default stop tokens from its Modelfile.
                // Sending an empty array would override and disable the defaults.
                stop: if request.stop.is_empty() {
                    None
                } else {
                    Some(request.stop)
                },
                temperature: request.temperature.or(Some(1.0)),
                ..Default::default()
            }),
            think,
            tools: if config.supports_tools.unwrap_or(false) {
                request
                    .tools
                    .into_iter()
                    .map(tool_into_ollama)
                    .collect::<Result<_>>()?
            } else {
                vec![]
            },
        })
    }

    fn settings(cx: &App) -> &OllamaSettings {
        &AllLanguageModelSettings::get_global(cx).ollama
    }

    fn api_url(cx: &App) -> SharedString {
        let api_url = &Self::settings(cx).api_url;
        if api_url.is_empty() {
            OLLAMA_API_URL.into()
        } else {
            SharedString::new(api_url.as_str())
        }
    }

    fn has_custom_url(cx: &App) -> bool {
        Self::settings(cx).api_url != OLLAMA_API_URL
    }
}

impl LanguageModelProviderState for OllamaLanguageModelProvider {
    type ObservableEntity = State;

    fn observable_entity(&self) -> Option<Entity<Self::ObservableEntity>> {
        Some(self.state.clone())
    }
}

impl LanguageModelProvider for OllamaLanguageModelProvider {
    fn id(&self) -> LanguageModelProviderId {
        PROVIDER_ID
    }

    fn name(&self) -> LanguageModelProviderName {
        PROVIDER_NAME
    }

    fn icon(&self) -> IconOrSvg {
        IconOrSvg::Icon(IconName::AiOllama)
    }

    fn default_model(&self, _: &App) -> Option<LanguageModel> {
        // We shouldn't try to select default model, because it might lead to a load call for an unloaded model.
        // In a constrained environment where user might not have enough resources it'll be a bad UX to select something
        // to load by default.
        None
    }

    fn default_fast_model(&self, _: &App) -> Option<LanguageModel> {
        // See explanation for default_model.
        None
    }

    fn provided_models(&self, cx: &App) -> Vec<LanguageModel> {
        let mut models = self
            .ollama_models(cx)
            .values()
            .map(language_model)
            .collect::<Vec<_>>();
        models.sort_by_key(|model| model.name());
        models
    }

    fn is_authenticated(&self, cx: &App) -> bool {
        self.state.read(cx).is_authenticated()
    }

    fn authenticate(&self, cx: &mut App) -> Task<Result<(), AuthenticateError>> {
        self.state.update(cx, |state, cx| state.authenticate(cx))
    }

    fn refresh_models(&self, cx: &mut App) {
        self.state
            .update(cx, |state, cx| state.restart_fetch_models_task(cx));
    }

    fn unload_models(&self, in_use: &[LanguageModel], cx: &mut App) {
        let unload = self
            .state
            .update(cx, |state, cx| state.unload_models(in_use, cx));
        cx.background_spawn(unload).detach();
    }

    fn settings_view(&self, _cx: &mut App) -> Option<ProviderSettingsView> {
        let state = self.state.clone();
        Some(ProviderSettingsView::SubPage(
            SubPageProviderSettings::new(move |window, cx| {
                cx.new(|cx| ConfigurationView::new(state.clone(), window, cx))
                    .into()
            })
            .description(InlineDescription::Text(
                "Run local models on your machine with Ollama.".into(),
            )),
        ))
    }
}

impl LanguageModelClient for OllamaLanguageModelProvider {
    fn stream_completion(
        &self,
        model: &LanguageModel,
        request: LanguageModelRequest,
        cx: &AsyncApp,
    ) -> BoxFuture<'static, Result<LanguageModelCompletionStream, LanguageModelCompletionError>>
    {
        let config = match cx.update(|cx| self.config(model, cx)) {
            Ok(config) => config,
            Err(error) => return async move { Err(error) }.boxed(),
        };
        let request_limiter = self.request_limiters.for_model(&model.id);
        let request = match Self::to_ollama_request(&config, request) {
            Ok(request) => request,
            Err(error) => return async move { Err(error.into()) }.boxed(),
        };

        if config.keep_alive.is_none() {
            cx.update(|cx| {
                self.state.update(cx, |state, _| {
                    state.loaded_models.insert(config.name.clone());
                })
            });
        }

        let http_client = self.http_client.clone();
        let (api_key, api_url, extra_headers, context_windows) =
            self.state.read_with(cx, |state, cx| {
                let api_url = OllamaLanguageModelProvider::api_url(cx);
                let extra_headers = OllamaLanguageModelProvider::settings(cx)
                    .custom_headers
                    .clone();
                (
                    state.api_key_state.key(&api_url),
                    api_url,
                    extra_headers,
                    state.context_windows.clone(),
                )
            });
        let store = cx.update(|cx| KeyValueStore::global(cx));

        let future = request_limiter.stream(async move {
            let mut request = request;
            let mut lowered = false;
            let stream = loop {
                let num_ctx = request
                    .options
                    .as_ref()
                    .and_then(|options| options.num_ctx)
                    .unwrap_or(config.max_tokens);
                let error = match stream_chat_completion(
                    http_client.as_ref(),
                    &api_url,
                    api_key.as_deref(),
                    &request,
                    &extra_headers,
                )
                .await
                {
                    Ok(stream) => {
                        if lowered {
                            remember_context_window(&config, num_ctx, &context_windows, &store)
                                .await;
                        }
                        break stream;
                    }
                    Err(error) => error,
                };
                if !is_out_of_memory(&error) {
                    return Err(error.into());
                }
                if !config.automatic_context || num_ctx <= MIN_AUTOMATIC_CONTEXT {
                    return Err(out_of_memory_error(&config.name, num_ctx, &error));
                }
                let smaller = (num_ctx / 2).max(MIN_AUTOMATIC_CONTEXT);
                log::warn!(
                    "Ollama ran out of memory loading {} with a {num_ctx}-token context, \
                    retrying with {smaller}",
                    config.name
                );
                if let Some(options) = request.options.as_mut() {
                    options.num_ctx = Some(smaller);
                }
                // Later requests this session, such as the title after a failed
                // turn, start here instead of repeating the failed loads. Only a
                // length that loads is saved to disk.
                context_windows
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .insert(config.name.clone(), smaller);
                lowered = true;
            };
            Ok(map_to_language_model_completion_events(stream))
        });

        future.map_ok(|f| f.boxed()).boxed()
    }
}

// SIMPLIFICATION: Ollama reports a failed load only as text in a 500 response,
// so this matches the CUDA and ggml wording. A backend that words it differently
// gets the error shown without the smaller retry.
fn is_out_of_memory(error: &anyhow::Error) -> bool {
    let message = format!("{error:#}");
    message.contains("out of memory") || message.contains("failed to allocate")
}

fn out_of_memory_error(
    model_name: &str,
    num_ctx: u64,
    error: &anyhow::Error,
) -> LanguageModelCompletionError {
    // Not transient: the thread would otherwise retry a load that takes over
    // a minute to fail each time.
    LanguageModelCompletionError::from_provider_response(
        PROVIDER_NAME,
        None,
        None,
        format!(
            "Ollama ran out of memory loading {model_name} with a context of {num_ctx} tokens. \
            Set a smaller Max Context in the Ollama settings, or close what else is using \
            the GPU.\n\n{error:#}"
        ),
        None,
        ProviderErrorCategory::Other,
    )
}

async fn remember_context_window(
    config: &ollama::Model,
    num_ctx: u64,
    context_windows: &Mutex<HashMap<String, u64>>,
    store: &KeyValueStore,
) {
    context_windows
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(config.name.clone(), num_ctx);
    let Some(digest) = config.digest.clone() else {
        return;
    };
    let saved = SavedContextWindow { digest, num_ctx };
    let Some(json) = serde_json::to_string(&saved).log_err() else {
        return;
    };
    store
        .scoped(CONTEXT_WINDOWS_NAMESPACE)
        .write(config.name.clone(), json)
        .await
        .log_err();
}

fn language_model(model: &ollama::Model) -> LanguageModel {
    LanguageModel {
        supports_tools: model.supports_tools.unwrap_or(false),
        supports_images: model.supports_vision.unwrap_or(false),
        supports_thinking: ollama_supports_thinking(model),
        supports_disabling_thinking: ollama_supports_disabling_thinking(model),
        supported_effort_levels: ollama_effort_levels(model).into(),
        disabled_reason: model.disabled.as_ref().map(|d| DisabledReason::new(d)),
        ..LanguageModel::new(
            LanguageModelId::from(model.name.clone()),
            LanguageModelName::from(model.display_name().to_string()),
            PROVIDER_ID,
            PROVIDER_NAME,
            format!("ollama/{}", model.id()),
            model.max_token_count(),
        )
    }
}

fn map_to_language_model_completion_events(
    stream: Pin<Box<dyn Stream<Item = anyhow::Result<ChatResponseDelta>> + Send>>,
) -> impl Stream<Item = Result<LanguageModelCompletionEvent, LanguageModelCompletionError>> {
    struct State {
        stream: Pin<Box<dyn Stream<Item = anyhow::Result<ChatResponseDelta>> + Send>>,
        used_tools: bool,
    }

    // We need to create a ToolUse and Stop event from a single
    // response from the original stream
    let stream = stream::unfold(
        State {
            stream,
            used_tools: false,
        },
        async move |mut state| {
            let response = state.stream.next().await?;

            let delta = match response {
                Ok(delta) => delta,
                Err(e) => {
                    let event = Err(LanguageModelCompletionError::from(anyhow!(e)));
                    return Some((vec![event], state));
                }
            };

            let mut events = Vec::new();

            match delta.message {
                ChatMessage::User { content, images: _ } => {
                    events.push(Ok(LanguageModelCompletionEvent::Text(content)));
                }
                ChatMessage::System { content } => {
                    events.push(Ok(LanguageModelCompletionEvent::Text(content)));
                }
                ChatMessage::Tool { content, .. } => {
                    events.push(Ok(LanguageModelCompletionEvent::Text(content)));
                }
                ChatMessage::Assistant {
                    content,
                    tool_calls,
                    images: _,
                    thinking,
                } => {
                    if let Some(text) = thinking {
                        events.push(Ok(LanguageModelCompletionEvent::Thinking {
                            text,
                            signature: None,
                        }));
                    }

                    if let Some(tool_call) = tool_calls.and_then(|v| v.into_iter().next()) {
                        let OllamaToolCall { id, function } = tool_call;
                        let event = LanguageModelCompletionEvent::ToolUse(LanguageModelToolUse {
                            id: LanguageModelToolUseId::from(id),
                            name: Arc::from(function.name),
                            raw_input: function.arguments.to_string(),
                            input: language_model::LanguageModelToolUseInput::Json(
                                function.arguments,
                            ),
                            is_input_complete: true,
                            thought_signature: None,
                        });
                        events.push(Ok(event));
                        state.used_tools = true;
                    } else if !content.is_empty() {
                        events.push(Ok(LanguageModelCompletionEvent::Text(content)));
                    }
                }
            };

            if delta.done {
                events.push(Ok(LanguageModelCompletionEvent::UsageUpdate(TokenUsage {
                    input_tokens: delta.prompt_eval_count.unwrap_or(0),
                    output_tokens: delta.eval_count.unwrap_or(0),
                    cache_creation_input_tokens: 0,
                    cache_read_input_tokens: 0,
                })));
                if state.used_tools {
                    state.used_tools = false;
                    events.push(Ok(LanguageModelCompletionEvent::Stop(StopReason::ToolUse)));
                } else {
                    events.push(Ok(LanguageModelCompletionEvent::Stop(StopReason::EndTurn)));
                }
            }

            Some((events, state))
        },
    );

    stream.flat_map(futures::stream::iter)
}

struct ConfigurationView {
    api_key_editor: Entity<InputField>,
    api_url_editor: Entity<InputField>,
    context_window_editor: Entity<InputField>,
    state: Entity<State>,
}

impl ConfigurationView {
    pub fn new(state: Entity<State>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let api_key_editor = cx.new(|cx| InputField::new(window, cx, "63e02e...").label("API key"));

        let api_url_editor = cx.new(|cx| {
            let input = InputField::new(window, cx, OLLAMA_API_URL).label("API URL");
            input.set_text(&OllamaLanguageModelProvider::api_url(cx), window, cx);
            input
        });

        let context_window_editor = cx.new(|cx| {
            let input = InputField::new(window, cx, "Auto").label("Max Context");
            if let Some(context_window) = OllamaLanguageModelProvider::settings(cx).context_window {
                input.set_text(&context_window.to_string(), window, cx);
            }
            input
        });

        cx.observe(&state, |_, _, cx| {
            cx.notify();
        })
        .detach();

        Self {
            api_key_editor,
            api_url_editor,
            context_window_editor,
            state,
        }
    }

    fn retry_connection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let has_api_url = OllamaLanguageModelProvider::has_custom_url(cx);
        let has_api_key = self
            .state
            .read_with(cx, |state, _| state.api_key_state.has_key());
        if !has_api_url {
            self.save_api_url(cx);
        }
        if !has_api_key {
            self.save_api_key(&Default::default(), window, cx);
        }

        self.state.update(cx, |state, cx| {
            state.restart_fetch_models_task(cx);
        });
    }

    fn save_api_key(&mut self, _: &menu::Confirm, window: &mut Window, cx: &mut Context<Self>) {
        let api_key = self.api_key_editor.read(cx).text(cx).trim().to_string();
        if api_key.is_empty() {
            return;
        }

        // url changes can cause the editor to be displayed again
        self.api_key_editor
            .update(cx, |input, cx| input.set_text("", window, cx));

        let state = self.state.clone();
        cx.spawn_in(window, async move |_, cx| {
            state
                .update(cx, |state, cx| state.set_api_key(Some(api_key), cx))
                .await
        })
        .detach_and_log_err(cx);
    }

    fn reset_api_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.api_key_editor
            .update(cx, |input, cx| input.set_text("", window, cx));

        let state = self.state.clone();
        cx.spawn_in(window, async move |_, cx| {
            state
                .update(cx, |state, cx| state.set_api_key(None, cx))
                .await
        })
        .detach_and_log_err(cx);

        cx.notify();
    }

    fn save_api_url(&self, cx: &mut Context<Self>) {
        let api_url = self.api_url_editor.read(cx).text(cx).trim().to_string();
        let current_url = OllamaLanguageModelProvider::api_url(cx);
        if !api_url.is_empty() && &api_url != &current_url {
            let fs = <dyn Fs>::global(cx);
            update_settings_file(fs, cx, move |settings, _| {
                settings
                    .language_models
                    .get_or_insert_default()
                    .ollama
                    .get_or_insert_default()
                    .api_url = Some(api_url);
            });
        }
    }

    fn reset_api_url(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.api_url_editor
            .update(cx, |input, cx| input.set_text("", window, cx));
        let fs = <dyn Fs>::global(cx);
        update_settings_file(fs, cx, |settings, _cx| {
            if let Some(settings) = settings
                .language_models
                .as_mut()
                .and_then(|models| models.ollama.as_mut())
            {
                settings.api_url = Some(OLLAMA_API_URL.into());
            }
        });
        cx.notify();
    }

    fn save_context_window(&mut self, cx: &mut Context<Self>) {
        let context_window_str = self
            .context_window_editor
            .read(cx)
            .text(cx)
            .trim()
            .to_string();
        let current_context_window = OllamaLanguageModelProvider::settings(cx).context_window;

        if let Ok(context_window) = context_window_str.parse::<u64>() {
            if Some(context_window) != current_context_window {
                set_context_window(Some(context_window), cx);
            }
        } else if context_window_str.is_empty() && current_context_window.is_some() {
            set_context_window(None, cx);
        }
    }

    fn reset_context_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.context_window_editor
            .update(cx, |input, cx| input.set_text("", window, cx));
        set_context_window(None, cx);
        cx.notify();
    }

    fn render_instructions(cx: &App) -> Div {
        v_flex()
            .gap_2()
            .child(
                Label::new(
                    "Run LLMs locally on your machine with Ollama, or connect to an Ollama server. \
                Can provide access to Llama, Mistral, Gemma, and hundreds of other models.",
                )
                .color(Color::Muted),
            )
            .child(Label::new("To use local Ollama:").color(Color::Muted))
            .child(
                List::new()
                    .child(
                        ListBulletItem::new("")
                            .child(
                                Label::new("Download and install Ollama from").color(Color::Muted),
                            )
                            .child(ButtonLink::new("ollama.com", "https://ollama.com/download")),
                    )
                    .child(
                        ListBulletItem::new("")
                            .child(
                                Label::new("Start Ollama and download a model:")
                                    .color(Color::Muted),
                            )
                            .child(Label::new("ollama run gpt-oss:20b").inline_code(cx)),
                    )
                    .child(
                        ListBulletItem::new(
                            "Click 'Connect' below to start using Ollama in Codebreu",
                        )
                        .label_color(Color::Muted),
                    ),
            )
            .child(
                Label::new(
                    "Alternatively, you can connect to an Ollama server by specifying its \
                URL and API key (may not be required):",
                )
                .color(Color::Muted),
            )
    }

    fn render_api_key_editor(&self, cx: &Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let env_var_set = state.api_key_state.is_from_env_var();
        let configured_card_label = if env_var_set {
            format!("API key set in {API_KEY_ENV_VAR_NAME} environment variable.")
        } else {
            "API key configured".to_string()
        };

        let api_key_control = if !state.api_key_state.has_key() {
            self.api_key_editor.clone().into_any_element()
        } else {
            ConfiguredApiCard::new("ollama-reset-key", configured_card_label)
                .disabled(env_var_set)
                .on_click(cx.listener(|this, _, window, cx| this.reset_api_key(window, cx)))
                .when(env_var_set, |this| {
                    this.tooltip_label(format!("To reset your API key, unset the {API_KEY_ENV_VAR_NAME} environment variable."))
                })
                .into_any_element()
        };

        v_flex()
          .on_action(cx.listener(Self::save_api_key))
          .child(api_key_control)
          .gap_1p5()
          .mb_2()
          .child(
              Label::new(
                  format!("You can also set the {API_KEY_ENV_VAR_NAME} environment variable and restart Codebreu.")
              )
              .size(LabelSize::Small)
              .color(Color::Muted),
          )
    }

    fn render_context_window_editor(&self, cx: &Context<Self>) -> Div {
        let settings = OllamaLanguageModelProvider::settings(cx);
        let custom_context_window_set = settings.context_window.is_some();

        if custom_context_window_set {
            h_flex()
                .p_1()
                .justify_between()
                .rounded_md()
                .border_1()
                .border_color(cx.theme().colors().border_variant)
                .bg(cx.theme().colors().background.opacity(0.5))
                .child(
                    h_flex()
                        .gap_1()
                        .child(Icon::new(IconName::Check).color(Color::Success))
                        .child(Label::new(format!(
                            "Max Context: {} tokens",
                            settings.context_window.unwrap()
                        ))),
                )
                .child(
                    Button::new("reset-context-window", "Use Auto")
                        .style(ButtonStyle::Outlined)
                        .label_size(LabelSize::Small)
                        .start_icon(Icon::new(IconName::Undo).size(IconSize::Small))
                        .on_click(
                            cx.listener(|this, _, window, cx| {
                                this.reset_context_window(window, cx)
                            }),
                        ),
                )
        } else {
            v_flex()
                .on_action(
                    cx.listener(|this, _: &menu::Confirm, _window, cx| {
                        this.save_context_window(cx)
                    }),
                )
                .child(self.context_window_editor.clone())
                .gap_1p5()
                .child(
                    Label::new(
                        "Auto (recommended) uses the Modelfile's num_ctx, or up to 131072 \
                        tokens, and less if the model runs out of memory.",
                    )
                    .size(LabelSize::Small)
                    .color(Color::Muted),
                )
        }
    }

    fn render_api_url_editor(&self, cx: &Context<Self>) -> Div {
        let api_url = OllamaLanguageModelProvider::api_url(cx);
        let custom_api_url_set = api_url != OLLAMA_API_URL;

        if custom_api_url_set {
            h_flex()
                .p_1()
                .justify_between()
                .rounded_md()
                .border_1()
                .border_color(cx.theme().colors().border_variant)
                .bg(cx.theme().colors().background.opacity(0.5))
                .child(
                    h_flex()
                        .gap_1()
                        .child(Icon::new(IconName::Check).color(Color::Success))
                        .child(Label::new(api_url)),
                )
                .child(
                    Button::new("reset-api-url", "Reset API URL")
                        .style(ButtonStyle::Outlined)
                        .label_size(LabelSize::Small)
                        .start_icon(Icon::new(IconName::Undo).size(IconSize::Small))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.reset_api_url(window, cx)),
                        ),
                )
        } else {
            v_flex()
                .on_action(cx.listener(|this, _: &menu::Confirm, _window, cx| {
                    this.save_api_url(cx);
                    cx.notify();
                }))
                .gap_2()
                .child(self.api_url_editor.clone())
        }
    }
}

impl Render for ConfigurationView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_authenticated = self.state.read(cx).is_authenticated();

        v_flex()
            .gap_2()
            .child(Headline::new("Ollama").size(HeadlineSize::Small))
            .child(Self::render_instructions(cx))
            .child(self.render_api_url_editor(cx))
            .child(self.render_context_window_editor(cx))
            .child(self.render_api_key_editor(cx))
            .child(Divider::horizontal())
            .child(
                h_flex()
                    .pt_2()
                    .w_full()
                    .justify_between()
                    .gap_1()
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .map(|this| {
                                if is_authenticated {
                                    this.child(
                                        Button::new("ollama-site", "Ollama")
                                            .style(ButtonStyle::OutlinedGhost)
                                            .size(ButtonSize::Medium)
                                            .end_icon(
                                                Icon::new(IconName::ArrowUpRight)
                                                    .size(IconSize::XSmall)
                                                    .color(Color::Muted),
                                            )
                                            .on_click(move |_, _, cx| cx.open_url(OLLAMA_SITE))
                                            .into_any_element(),
                                    )
                                } else {
                                    this.child(
                                        Button::new("download_ollama_button", "Download Ollama")
                                            .style(ButtonStyle::OutlinedGhost)
                                            .size(ButtonSize::Medium)
                                            .end_icon(
                                                Icon::new(IconName::ArrowUpRight)
                                                    .size(IconSize::XSmall)
                                                    .color(Color::Muted),
                                            )
                                            .on_click(move |_, _, cx| {
                                                cx.open_url(OLLAMA_DOWNLOAD_URL)
                                            })
                                            .into_any_element(),
                                    )
                                }
                            })
                            .child(
                                Button::new("view-models", "View All Models")
                                    .style(ButtonStyle::OutlinedGhost)
                                    .size(ButtonSize::Medium)
                                    .end_icon(
                                        Icon::new(IconName::ArrowUpRight)
                                            .size(IconSize::XSmall)
                                            .color(Color::Muted),
                                    )
                                    .on_click(move |_, _, cx| cx.open_url(OLLAMA_LIBRARY_URL)),
                            ),
                    )
                    .map(|this| {
                        if is_authenticated {
                            this.child(
                                ButtonLike::new("connected")
                                    .size(ButtonSize::Medium)
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .child(Icon::new(IconName::Check).color(Color::Success))
                                            .child(Label::new("Connected")),
                                    )
                                    .child(
                                        IconButton::new("refresh-models", IconName::RotateCcw)
                                            .icon_size(IconSize::Small)
                                            .tooltip(Tooltip::text("Refresh Models"))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.state.update(cx, |state, _| {
                                                    state.fetched_models.clear();
                                                });
                                                this.retry_connection(window, cx);
                                            })),
                                    ),
                            )
                        } else {
                            this.child(
                                Button::new("retry_ollama_models", "Connect")
                                    .style(ButtonStyle::Outlined)
                                    .size(ButtonSize::Medium)
                                    .start_icon(
                                        Icon::new(IconName::PlayOutlined).size(IconSize::XSmall),
                                    )
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.retry_connection(window, cx)
                                    })),
                            )
                        }
                    }),
            )
    }
}

fn merge_settings_into_models(
    models: &mut HashMap<String, ollama::Model>,
    available_models: &[AvailableModel],
    context_window: Option<u64>,
) {
    for setting_model in available_models {
        if let Some(model) = models.get_mut(&setting_model.name) {
            if context_window.is_none() {
                model.max_tokens = setting_model.max_tokens;
                model.automatic_context = false;
            }
            model.display_name = setting_model.display_name.clone();
            model.keep_alive = setting_model.keep_alive.clone();
            model.supports_tools = setting_model.supports_tools;
            model.supports_vision = setting_model.supports_images;
            model.supports_thinking = setting_model.supports_thinking;
        } else {
            models.insert(
                setting_model.name.clone(),
                ollama::Model {
                    name: setting_model.name.clone(),
                    display_name: setting_model.display_name.clone(),
                    max_tokens: context_window.unwrap_or(setting_model.max_tokens),
                    keep_alive: setting_model.keep_alive.clone(),
                    supports_tools: setting_model.supports_tools,
                    supports_vision: setting_model.supports_images,
                    supports_thinking: setting_model.supports_thinking,
                    thinking: None,
                    disabled: None,
                    automatic_context: false,
                    digest: None,
                },
            );
        }
    }
}

fn ollama_supports_disabling_thinking(model: &ollama::Model) -> bool {
    model
        .thinking
        .as_ref()
        .is_none_or(|thinking| thinking.values.contains(&ThinkingValue::Boolean(false)))
}

// Models whose advertised values can't turn thinking on (e.g. only `"none"`)
// are treated as non-thinking
fn ollama_supports_thinking(model: &ollama::Model) -> bool {
    model.supports_thinking.unwrap_or(false)
        && model.thinking.as_ref().is_none_or(|thinking| {
            thinking.values.iter().any(|value| match value {
                ThinkingValue::Boolean(enabled) => *enabled,
                ThinkingValue::Level(level) => is_selectable_ollama_effort(level),
            })
        })
}

fn ollama_effort_levels(model: &ollama::Model) -> Vec<LanguageModelEffortLevel> {
    if !ollama_supports_thinking(model) {
        return Vec::new();
    }

    let Some(thinking) = &model.thinking else {
        return Vec::new();
    };

    thinking
        .values
        .iter()
        .filter_map(|value| {
            let ThinkingValue::Level(value) = value else {
                return None;
            };
            if !is_selectable_ollama_effort(value) {
                return None;
            }
            let name = match value.as_str() {
                "minimal" => "Minimal".into(),
                "low" => "Low".into(),
                "medium" => "Medium".into(),
                "high" => "High".into(),
                "xhigh" => "Extra High".into(),
                "max" => "Max".into(),
                _ => SharedString::from(value.clone()),
            };
            Some(LanguageModelEffortLevel {
                name,
                value: SharedString::from(value.clone()),
                is_default: matches!(
                    &thinking.default,
                    ThinkingValue::Level(default) if default == value
                ),
                supports_disabling_thinking: None,
            })
        })
        .collect()
}

// A "none" level disables thinking, so the picker shouldn't offer it while thinking is on.
// Ollama still accepts it, so requests pass it through unchanged.
fn is_selectable_ollama_effort(value: &str) -> bool {
    value != "none"
}

fn ollama_thinking_value(
    model: &ollama::Model,
    request: &LanguageModelRequest,
) -> Option<ThinkingValue> {
    model.supports_thinking.map(|_| {
        if !ollama_supports_thinking(model) || !request.thinking_allowed {
            return ThinkingValue::Boolean(false);
        }

        let thinking = model.thinking.as_ref();
        request
            .thinking_effort
            .clone()
            .map(ThinkingValue::Level)
            .filter(|effort| thinking.is_some_and(|thinking| thinking.values.contains(effort)))
            .or_else(|| {
                thinking.and_then(|thinking| {
                    if let ThinkingValue::Level(default) = &thinking.default {
                        Some(ThinkingValue::Level(default.clone()))
                    } else {
                        None
                    }
                })
            })
            .unwrap_or(ThinkingValue::Boolean(true))
    })
}

fn tool_into_ollama(tool: LanguageModelRequestTool) -> Result<ollama::OllamaTool> {
    let input_schema = match tool.input {
        language_model::LanguageModelRequestToolInput::Function { input_schema, .. } => {
            input_schema
        }
        language_model::LanguageModelRequestToolInput::Custom { .. } => {
            anyhow::bail!("Ollama does not support custom tools");
        }
    };
    Ok(ollama::OllamaTool::Function {
        function: OllamaFunctionTool {
            name: tool.name,
            description: Some(tool.description),
            parameters: Some(input_schema),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_settings_preserves_display_names_for_similar_models() {
        // Regression test for https://github.com/zed-industries/zed/issues/43646
        // When multiple models share the same base name (e.g., qwen2.5-coder:1.5b and qwen2.5-coder:3b),
        // each model should get its own display_name from settings, not a random one.

        let mut models: HashMap<String, ollama::Model> = HashMap::default();
        models.insert(
            "qwen2.5-coder:1.5b".to_string(),
            ollama::Model {
                name: "qwen2.5-coder:1.5b".to_string(),
                display_name: None,
                max_tokens: 4096,
                keep_alive: None,
                supports_tools: None,
                supports_vision: None,
                supports_thinking: None,
                thinking: None,
                disabled: None,
                automatic_context: false,
                digest: None,
            },
        );
        models.insert(
            "qwen2.5-coder:3b".to_string(),
            ollama::Model {
                name: "qwen2.5-coder:3b".to_string(),
                display_name: None,
                max_tokens: 4096,
                keep_alive: None,
                supports_tools: None,
                supports_vision: None,
                supports_thinking: None,
                thinking: None,
                disabled: None,
                automatic_context: false,
                digest: None,
            },
        );

        let available_models = vec![
            AvailableModel {
                name: "qwen2.5-coder:1.5b".to_string(),
                display_name: Some("QWEN2.5 Coder 1.5B".to_string()),
                max_tokens: 5000,
                keep_alive: None,
                supports_tools: Some(true),
                supports_images: None,
                supports_thinking: None,
            },
            AvailableModel {
                name: "qwen2.5-coder:3b".to_string(),
                display_name: Some("QWEN2.5 Coder 3B".to_string()),
                max_tokens: 6000,
                keep_alive: None,
                supports_tools: Some(true),
                supports_images: None,
                supports_thinking: None,
            },
        ];

        merge_settings_into_models(&mut models, &available_models, None);

        let model_1_5b = models
            .get("qwen2.5-coder:1.5b")
            .expect("1.5b model missing");
        let model_3b = models.get("qwen2.5-coder:3b").expect("3b model missing");

        assert_eq!(
            model_1_5b.display_name,
            Some("QWEN2.5 Coder 1.5B".to_string()),
            "1.5b model should have its own display_name"
        );
        assert_eq!(model_1_5b.max_tokens, 5000);

        assert_eq!(
            model_3b.display_name,
            Some("QWEN2.5 Coder 3B".to_string()),
            "3b model should have its own display_name"
        );
        assert_eq!(model_3b.max_tokens, 6000);
    }

    #[test]
    fn test_temperature_defaults_to_one_and_can_be_overridden() {
        let temperature = |requested| {
            let request = LanguageModelRequest {
                temperature: requested,
                ..Default::default()
            };
            let config = ollama::Model::new("model", None, None, None, None, None);
            OllamaLanguageModelProvider::to_ollama_request(&config, request)
                .unwrap()
                .options
                .unwrap()
                .temperature
        };

        assert_eq!(temperature(None), Some(1.0));
        assert_eq!(temperature(Some(0.8)), Some(0.8));
    }

    struct TestCredentialsProvider;

    impl CredentialsProvider for TestCredentialsProvider {
        fn read_credentials<'a>(
            &'a self,
            _url: &'a str,
            _cx: &'a AsyncApp,
        ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<(String, Vec<u8>)>>> + 'a>>
        {
            Box::pin(async { Ok(None) })
        }

        fn write_credentials<'a>(
            &'a self,
            _url: &'a str,
            _username: &'a str,
            _password: &'a [u8],
            _cx: &'a AsyncApp,
        ) -> Pin<Box<dyn std::future::Future<Output = Result<()>> + 'a>> {
            Box::pin(async { Ok(()) })
        }

        fn delete_credentials<'a>(
            &'a self,
            _url: &'a str,
            _cx: &'a AsyncApp,
        ) -> Pin<Box<dyn std::future::Future<Output = Result<()>> + 'a>> {
            Box::pin(async { Ok(()) })
        }
    }

    #[gpui::test]
    async fn test_unloads_only_unused_models_without_a_keep_alive_setting(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(|cx| {
            let mut settings_store = SettingsStore::test(cx);
            settings_store
                .set_user_settings(
                    r#"{"language_models": {"ollama": {
                        "auto_discover": false,
                        "available_models": [
                            {"name": "used", "max_tokens": 4096},
                            {"name": "unused", "max_tokens": 4096},
                            {"name": "kept-by-settings", "max_tokens": 4096, "keep_alive": -1},
                            {"name": "never-loaded", "max_tokens": 4096}
                        ]
                    }}}"#,
                    cx,
                )
                .unwrap();
            cx.set_global(settings_store);
        });

        let unloaded = Arc::new(parking_lot::Mutex::new(Vec::new()));
        let http_client = http_client::FakeHttpClient::create({
            let unloaded = unloaded.clone();
            move |mut request| {
                let unloaded = unloaded.clone();
                async move {
                    if request.uri().path() == "/api/generate" {
                        let mut body = String::new();
                        futures::AsyncReadExt::read_to_string(request.body_mut(), &mut body)
                            .await?;
                        let body: serde_json::Value = serde_json::from_str(&body)?;
                        assert_eq!(body["keep_alive"], 0);
                        unloaded
                            .lock()
                            .push(body["model"].as_str().unwrap_or_default().to_string());
                    }
                    Ok(http_client::Response::builder()
                        .status(200)
                        .body(http_client::AsyncBody::default())?)
                }
            }
        });
        let provider = cx.update(|cx| {
            OllamaLanguageModelProvider::new(http_client, Arc::new(TestCredentialsProvider), cx)
        });
        let model =
            |name: &str| language_model(&ollama::Model::new(name, None, None, None, None, None));

        for name in ["used", "unused", "kept-by-settings"] {
            let stream = provider
                .stream_completion(&model(name), Default::default(), &cx.to_async())
                .await
                .unwrap();
            drop(stream);
        }

        cx.update(|cx| provider.unload_models(&[model("used")], cx));
        cx.run_until_parked();
        assert_eq!(std::mem::take(&mut *unloaded.lock()), ["unused"]);

        cx.update(|cx| cx.shutdown());
        assert_eq!(*unloaded.lock(), ["used"]);
    }

    #[gpui::test]
    async fn restart_fetch_models_task_records_error_on_failure(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            let settings_store = SettingsStore::test(cx);
            cx.set_global(settings_store);
        });

        let http_client = http_client::FakeHttpClient::create(|_request| async move {
            Ok(http_client::Response::builder()
                .status(500)
                .body(http_client::AsyncBody::from("server error"))?)
        });
        let provider = cx.update(|cx| {
            OllamaLanguageModelProvider::new(http_client, Arc::new(TestCredentialsProvider), cx)
        });

        cx.update(|cx| {
            provider
                .state
                .update(cx, |state, cx| state.restart_fetch_models_task(cx))
        });
        cx.run_until_parked();

        let error = cx.read(|cx| provider.state.read(cx).last_fetch_models_error.clone());
        assert!(
            error.is_some(),
            "a failed model fetch should be recorded, not silently dropped"
        );
    }

    /// A fake Ollama with one model trained for 1M tokens. Chat requests above
    /// `fits` tokens of context fail the way a real out-of-memory load does.
    fn fake_ollama(
        name: &'static str,
        digest: Arc<parking_lot::Mutex<&'static str>>,
        fits: u64,
        requested: Arc<parking_lot::Mutex<Vec<u64>>>,
    ) -> Arc<dyn HttpClient> {
        http_client::FakeHttpClient::create(move |mut request| {
            let digest = digest.clone();
            let requested = requested.clone();
            async move {
                let mut body = String::new();
                futures::AsyncReadExt::read_to_string(request.body_mut(), &mut body).await?;
                let (status, response) = match request.uri().path() {
                    "/api/tags" => (
                        200,
                        serde_json::json!({"models": [{
                            "name": name,
                            "modified_at": "",
                            "size": 0,
                            "digest": *digest.lock(),
                            "details": {
                                "format": "gguf",
                                "family": "qwen4exp",
                                "parameter_size": "35B",
                                "quantization_level": "Q4_K_M",
                            },
                        }]})
                        .to_string(),
                    ),
                    "/api/show" => (
                        200,
                        serde_json::json!({
                            "capabilities": ["completion", "tools"],
                            "model_info": {
                                "general.architecture": "qwen4exp",
                                "qwen4exp.context_length": 1_048_576,
                            },
                        })
                        .to_string(),
                    ),
                    "/api/chat" => {
                        let body: serde_json::Value = serde_json::from_str(&body)?;
                        let num_ctx = body["options"]["num_ctx"].as_u64().unwrap_or_default();
                        requested.lock().push(num_ctx);
                        if num_ctx > fits {
                            (
                                500,
                                serde_json::json!({"error": "llama-server startup failed: \
                                    cudaMalloc failed: out of memory"})
                                .to_string(),
                            )
                        } else {
                            (
                                200,
                                serde_json::json!({
                                    "model": name,
                                    "created_at": "",
                                    "message": {"role": "assistant", "content": "Hi"},
                                    "done": true,
                                })
                                .to_string(),
                            )
                        }
                    }
                    _ => (200, String::new()),
                };
                Ok(http_client::Response::builder()
                    .status(status)
                    .body(http_client::AsyncBody::from(response))?)
            }
        })
    }

    fn fetched_model(
        provider: &OllamaLanguageModelProvider,
        name: &str,
        cx: &mut gpui::TestAppContext,
    ) -> LanguageModel {
        cx.update(|cx| {
            provider
                .state
                .update(cx, |state, cx| state.restart_fetch_models_task(cx))
        });
        cx.run_until_parked();
        cx.update(|cx| {
            provider
                .provided_models(cx)
                .into_iter()
                .find(|model| model.id.0.as_ref() == name)
                .unwrap()
        })
    }

    #[gpui::test]
    async fn test_automatic_context_is_capped_and_halved_until_the_model_loads(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(|cx| {
            let settings_store = SettingsStore::test(cx);
            cx.set_global(settings_store);
        });
        // The test key-value store is shared by every test in this process.
        let name = "halving-test:35b";
        let digest = Arc::new(parking_lot::Mutex::new("first-digest"));
        let requested = Arc::new(parking_lot::Mutex::new(Vec::new()));
        let new_provider = |cx: &mut gpui::TestAppContext| {
            let http_client = fake_ollama(name, digest.clone(), 65_536, requested.clone());
            cx.update(|cx| {
                OllamaLanguageModelProvider::new(http_client, Arc::new(TestCredentialsProvider), cx)
            })
        };

        let provider = new_provider(cx);
        let model = fetched_model(&provider, name, cx);
        assert_eq!(model.max_token_count, 131_072);

        drop(
            provider
                .stream_completion(&model, Default::default(), &cx.to_async())
                .await
                .unwrap(),
        );
        assert_eq!(std::mem::take(&mut *requested.lock()), [131_072, 65_536]);

        // The size that loaded is kept after a restart, so the failed try is not repeated.
        let provider = new_provider(cx);
        let model = fetched_model(&provider, name, cx);
        assert_eq!(model.max_token_count, 65_536);
        drop(
            provider
                .stream_completion(&model, Default::default(), &cx.to_async())
                .await
                .unwrap(),
        );
        assert_eq!(std::mem::take(&mut *requested.lock()), [65_536]);

        // A re-pulled model starts again from the cap.
        *digest.lock() = "second-digest";
        let provider = new_provider(cx);
        let model = fetched_model(&provider, name, cx);
        assert_eq!(model.max_token_count, 131_072);
    }

    #[gpui::test]
    async fn test_out_of_memory_at_the_smallest_context_is_shown_without_retrying(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(|cx| {
            let settings_store = SettingsStore::test(cx);
            cx.set_global(settings_store);
        });
        let name = "never-fits-test:35b";
        let requested = Arc::new(parking_lot::Mutex::new(Vec::new()));
        let http_client = fake_ollama(
            name,
            Arc::new(parking_lot::Mutex::new("digest")),
            0,
            requested.clone(),
        );
        let provider = cx.update(|cx| {
            OllamaLanguageModelProvider::new(http_client, Arc::new(TestCredentialsProvider), cx)
        });
        let model = fetched_model(&provider, name, cx);

        let Err(error) = provider
            .stream_completion(&model, Default::default(), &cx.to_async())
            .await
        else {
            panic!("a model that never fits should fail to load");
        };
        assert_eq!(
            std::mem::take(&mut *requested.lock()),
            [131_072, 65_536, 32_768]
        );
        assert!(
            !error.is_transient(),
            "the thread should not retry the load"
        );
        let message = error.to_string();
        assert!(message.contains("ran out of memory"), "{message}");
        assert!(message.contains("32768"), "{message}");

        // The title request that follows a failed turn tries the smallest length only.
        let model = cx.update(|cx| {
            provider
                .provided_models(cx)
                .into_iter()
                .find(|model| model.id.0.as_ref() == name)
                .unwrap()
        });
        assert_eq!(model.max_token_count, 32_768);
        assert!(
            provider
                .stream_completion(&model, Default::default(), &cx.to_async())
                .await
                .is_err()
        );
        assert_eq!(*requested.lock(), [32_768]);
    }

    #[gpui::test]
    async fn test_set_context_window_saves_a_number_or_auto(cx: &mut gpui::TestAppContext) {
        let fs = fs::FakeFs::new(cx.executor());
        cx.update(|cx| {
            let store = SettingsStore::test(cx);
            cx.set_global(store);
            <dyn Fs>::set_global(fs.clone(), cx);
        });
        let settings_path = paths::settings_file();
        fs.create_dir(settings_path.parent().unwrap())
            .await
            .unwrap();
        let original = r#"{"language_models": {"ollama": {"api_url": "http://host:1"}}}"#;
        fs.insert_file(settings_path, original.as_bytes().to_vec())
            .await;

        let saved = async || -> serde_json::Value {
            let text = fs.load(settings_path).await.unwrap();
            let settings: serde_json::Value = serde_json::from_str(&text).unwrap();
            settings["language_models"]["ollama"].clone()
        };

        cx.update(|cx| set_context_window(Some(32_768), cx));
        cx.run_until_parked();
        assert_eq!(
            saved().await,
            serde_json::json!({"api_url": "http://host:1", "context_window": 32_768})
        );

        cx.update(|cx| set_context_window(None, cx));
        cx.run_until_parked();
        assert_eq!(
            saved().await,
            serde_json::json!({"api_url": "http://host:1"})
        );
    }

    fn thinking_model(values: Vec<ThinkingValue>, default: ThinkingValue) -> ollama::Model {
        ollama::Model {
            name: "thinking-model".to_string(),
            display_name: None,
            max_tokens: 4096,
            keep_alive: None,
            supports_tools: None,
            supports_vision: None,
            supports_thinking: Some(true),
            thinking: Some(ollama::Thinking { values, default }),
            disabled: None,
            automatic_context: false,
            digest: None,
        }
    }

    #[test]
    fn test_ollama_dynamic_thinking_levels() {
        let model = thinking_model(
            vec![
                ThinkingValue::Boolean(false),
                ThinkingValue::Level("low".to_string()),
                ThinkingValue::Level("high".to_string()),
                ThinkingValue::Level("max".to_string()),
            ],
            ThinkingValue::Level("max".to_string()),
        );

        assert!(ollama_supports_disabling_thinking(&model));

        let levels = ollama_effort_levels(&model);
        assert_eq!(
            levels
                .iter()
                .map(|level| level.value.as_ref())
                .collect::<Vec<_>>(),
            ["low", "high", "max"]
        );
        assert_eq!(
            levels
                .iter()
                .find(|level| level.is_default)
                .map(|level| level.value.as_ref()),
            Some("max")
        );
    }

    #[test]
    fn test_settings_context_sizes_are_not_lowered() {
        let mut models = HashMap::default();
        models.insert(
            "model".to_string(),
            ollama::Model {
                automatic_context: true,
                ..ollama::Model::new("model", Some(131_072), None, None, None, None)
            },
        );
        let available_models = vec![AvailableModel {
            name: "model".to_string(),
            display_name: None,
            max_tokens: 200_000,
            keep_alive: None,
            supports_tools: None,
            supports_images: None,
            supports_thinking: None,
        }];

        merge_settings_into_models(&mut models, &available_models, None);

        let model = &models["model"];
        assert_eq!(model.max_tokens, 200_000);
        assert!(!model.automatic_context);
    }

    #[test]
    fn test_ollama_boolean_thinking_controls() {
        let model = thinking_model(
            vec![ThinkingValue::Boolean(false), ThinkingValue::Boolean(true)],
            ThinkingValue::Boolean(false),
        );

        assert!(ollama_supports_disabling_thinking(&model));
        assert!(ollama_effort_levels(&model).is_empty());
    }

    #[test]
    fn test_ollama_thinking_request_value() {
        let model = thinking_model(
            vec![
                ThinkingValue::Level("low".to_string()),
                ThinkingValue::Level("max".to_string()),
            ],
            ThinkingValue::Level("max".to_string()),
        );

        assert!(!ollama_supports_disabling_thinking(&model));

        let request = LanguageModelRequest {
            thinking_allowed: true,
            ..Default::default()
        };
        assert_eq!(
            ollama_thinking_value(&model, &request),
            Some(ThinkingValue::Level("max".to_string()))
        );

        let request = LanguageModelRequest {
            thinking_allowed: true,
            thinking_effort: Some("low".to_string()),
            ..Default::default()
        };
        assert_eq!(
            ollama_thinking_value(&model, &request),
            Some(ThinkingValue::Level("low".to_string()))
        );

        let request = LanguageModelRequest::default();
        assert_eq!(
            ollama_thinking_value(&model, &request),
            Some(ThinkingValue::Boolean(false))
        );
    }

    #[test]
    fn test_ollama_thinking_request_value_ignores_unsupported_effort() {
        let stale_effort_request = LanguageModelRequest {
            thinking_allowed: true,
            thinking_effort: Some("xhigh".to_string()),
            ..Default::default()
        };

        let model = thinking_model(
            vec![
                ThinkingValue::Level("low".to_string()),
                ThinkingValue::Level("high".to_string()),
            ],
            ThinkingValue::Level("high".to_string()),
        );
        assert_eq!(
            ollama_thinking_value(&model, &stale_effort_request),
            Some(ThinkingValue::Level("high".to_string()))
        );

        let model = thinking_model(
            vec![ThinkingValue::Boolean(false), ThinkingValue::Boolean(true)],
            ThinkingValue::Boolean(true),
        );
        assert_eq!(
            ollama_thinking_value(&model, &stale_effort_request),
            Some(ThinkingValue::Boolean(true))
        );

        let model_without_thinking_info = ollama::Model {
            thinking: None,
            ..thinking_model(Vec::new(), ThinkingValue::Boolean(true))
        };
        assert_eq!(
            ollama_thinking_value(&model_without_thinking_info, &stale_effort_request),
            Some(ThinkingValue::Boolean(true))
        );
    }

    #[test]
    fn test_ollama_none_level_is_not_a_selectable_effort() {
        let model = thinking_model(
            vec![
                ThinkingValue::Level("none".to_string()),
                ThinkingValue::Level("minimal".to_string()),
                ThinkingValue::Level("high".to_string()),
            ],
            ThinkingValue::Level("none".to_string()),
        );

        let levels = ollama_effort_levels(&model);
        assert_eq!(
            levels
                .iter()
                .map(|level| (level.name.as_ref(), level.value.as_ref()))
                .collect::<Vec<_>>(),
            [("Minimal", "minimal"), ("High", "high")]
        );
        assert!(levels.iter().all(|level| !level.is_default));

        let none_effort_request = LanguageModelRequest {
            thinking_allowed: true,
            thinking_effort: Some("none".to_string()),
            ..Default::default()
        };
        assert_eq!(
            ollama_thinking_value(&model, &none_effort_request),
            Some(ThinkingValue::Level("none".to_string()))
        );

        let minimal_effort_request = LanguageModelRequest {
            thinking_allowed: true,
            thinking_effort: Some("minimal".to_string()),
            ..Default::default()
        };
        assert_eq!(
            ollama_thinking_value(&model, &minimal_effort_request),
            Some(ThinkingValue::Level("minimal".to_string()))
        );
    }

    #[test]
    fn test_ollama_models_supporting_only_none_do_not_support_thinking() {
        let model = thinking_model(
            vec![ThinkingValue::Level("none".to_string())],
            ThinkingValue::Level("none".to_string()),
        );

        assert!(!ollama_supports_thinking(&model));
        assert!(ollama_effort_levels(&model).is_empty());

        let request = LanguageModelRequest {
            thinking_allowed: true,
            thinking_effort: Some("none".to_string()),
            ..Default::default()
        };
        assert_eq!(
            ollama_thinking_value(&model, &request),
            Some(ThinkingValue::Boolean(false))
        );
    }
}
