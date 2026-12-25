---
title: Use a Local Model - Codebreu
description: Configure llama.cpp, Ollama, LM Studio, local OpenAI-compatible servers, and local edit prediction in Codebreu.
---

# Use a Local Model

Use local models when you run the model on your machine or on infrastructure you control.

| Local path                        | Codebreu AI features      | External Agents | Terminal Threads | Notes                                              |
| --------------------------------- | -------------------- | --------------- | ---------------- | -------------------------------------------------- |
| llama.cpp                         | Yes                  | Separate config | Separate config  | Configure a llama.cpp server for Codebreu AI features   |
| LM Studio                         | Yes                  | Separate config | Separate config  | Configure LM Studio for Codebreu AI features            |
| Ollama                            | Yes                  | Separate config | Separate config  | Configure Ollama for Codebreu AI features               |
| Local OpenAI-compatible server    | Yes                  | Separate config | Separate config  | Configure base URL, model, and key if needed       |
| Local/self-hosted edit prediction | Edit Prediction only | No              | No               | Uses [Edit Prediction](./edit-prediction.md) setup |

## Choosing a Model {#choosing-a-model}

The agent panel needs a model that supports **tool calling**, without it the
model can read your prompt but can't open files, search, or edit anything. Many
popular "coder" models are completion/fill-in-the-middle models and have no tool
support at all. Check before you commit to one:

```sh
ollama show <model>   # look for "tools" under Capabilities
```

| Model | Tools | Notes |
|---|---|---|
| `qwen3:8b` | Yes | Trained for agentic use; thinking mode improves tool *selection*. Good 8 GB VRAM pick |
| `qwen3-coder:30b` | Yes | Best local agentic coder, but ~18 GB, needs 24 GB VRAM |
| `devstral:24b` | Yes | Purpose-built for agentic SWE; ~14 GB |
| `qwen2.5-coder:7b` | Yes | Strong at completion, **weak at deciding to use tools**, often needs prompting |
| `llama3.1:8b` | Yes | Tool calling fine, code ability weak |
| `deepseek-coder-v2` | No | **No tool support**, completion/FIM only, cannot drive the agent |

**Sizing:** a Q4 model needs roughly its file size in VRAM. Exceeding your card
spills to system RAM and gets dramatically slower, Ollama will still run it, so
slowness is usually the symptom, not an error.

**Context windows are handled for you.** Ollama defaults to a small context
(2–4k tokens), which silently truncates tool definitions out of the prompt, the
single most common reason a local model "ignores" its tools. Codebreu reads each
model's real context length and sends it explicitly, so you don't have to set
`num_ctx` yourself.

**If local isn't enough:** agentic coding is genuinely hard below ~14B. A
practical split is a local model for completion and inline edits, with a
bring-your-own-key provider (Groq's free tier is fast and runs 32B-class models)
for agent mode. Local-first doesn't have to mean local-only.

## llama.cpp {#llama-cpp}

Use [llama.cpp](https://llama.app) and its built-in server for local models with Codebreu Agent, Inline Assistant, and similar model-backed Codebreu AI features.

1. Install llama.cpp from [llama.app](https://llama.app).
2. Start the server in [router mode](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md):

   ```sh
   llama serve
   ```

   It loads models from the llama.cpp cache on demand. To download and run a specific model in one step, pass `-hf`:

   ```sh
   llama serve -hf unsloth/gemma-4-26B-A4B-it-GGUF:BF16
   ```

3. In Codebreu, select a llama.cpp model from the model dropdown.

Codebreu automatically discovers the served models with their context length and tool/vision capabilities. In router mode these are refined once a model loads, via the server's `/models/sse` stream (which requires a recent llama.cpp build). To list models yourself instead, set `auto_discover` to `false`:

```json [settings]
{
  "language_models": {
    "llama.cpp": {
      "api_url": "http://localhost:8080",
      "auto_discover": false,
      "available_models": [
        {
          "name": "gemma-4-12b-it-GGUF:BF16",
          "display_name": "gemma-4-12b-it-GGUF:BF16",
          "max_tokens": 32768,
          "supports_tools": true,
          "supports_images": false
        }
      ]
    }
  }
}
```

### llama.cpp Context Length {#llama-cpp-context}

Codebreu uses the context length the server reports (`/props`). Override it for all models with `context_window`, or per model with `max_tokens` in `available_models`:

```json [settings]
{
  "language_models": {
    "llama.cpp": {
      "context_window": 8192
    }
  }
}
```

If your llama.cpp server requires a key, enter it in the provider UI or set `LLAMACPP_API_KEY`. For a remote server, set the API URL to its endpoint and provide the key (set on the server with `--api-key`).

## Ollama {#ollama}

Use Ollama for local models with Codebreu Agent, Inline Assistant, and similar model-backed Codebreu AI features.

1. Download and install Ollama from [ollama.com/download](https://ollama.com/download).
2. Pull a model:

   ```sh
   ollama pull mistral
   ```

3. Make sure the Ollama server is running. On macOS, open Ollama.app. On Linux or from a shell, run:

   ```sh
   ollama serve
   ```

4. In Codebreu, select an Ollama model from the model dropdown.

Codebreu automatically discovers models that Ollama has pulled. To disable autodiscovery and list models yourself, configure `auto_discover`:

```json [settings]
{
  "language_models": {
    "ollama": {
      "api_url": "http://localhost:11434",
      "auto_discover": false,
      "available_models": [
        {
          "name": "qwen2.5-coder",
          "display_name": "qwen 2.5 coder",
          "max_tokens": 32768,
          "supports_tools": true,
          "supports_thinking": true,
          "supports_images": true
        }
      ]
    }
  }
}
```

### Ollama Context Length {#ollama-context}

Codebreu sends the context length to Ollama as the `num_ctx` parameter. It uses the first of:

1. `context_window` for all models, or `max_tokens` in `available_models` for one model.
2. The `num_ctx` in the model's Modelfile.
3. The context length the model was trained for, up to `131072` tokens.

When a model runs out of memory while loading with the length from step 3, Codebreu halves it, down to `32768` tokens, and keeps the length that loaded until the model is pulled or rebuilt. If it still does not fit, the thread shows Ollama's error. Lengths you set in steps 1 and 2 are never changed.

To change `context_window` in the UI, click the context meter in a thread that uses an Ollama model, or edit **Max Context** in the Ollama provider settings. **Auto** removes the setting. With a new size, the next message reloads the model and rereads the whole thread, which can take minutes on a long one.

Set a context length for all Ollama models:

```json [settings]
{
  "language_models": {
    "ollama": {
      "context_window": 8192
    }
  }
}
```

You can also configure context length per model with `max_tokens` in `available_models`.

### Ollama Temperature {#ollama-temperature}

Codebreu sends a temperature of `1.0` to Ollama, which replaces the one saved in the Ollama model. To use another value:

```json [settings]
{
  "agent": {
    "model_parameters": [{ "provider": "ollama", "temperature": 0.8 }]
  }
}
```

### Thread Titles {#local-thread-titles}

Unless `agent.thread_summary_model` is set, or your default model's provider has a fast model, a thread makes its title with its own model, including after you switch models. A second local model would push the first out of memory. If a title fails, the first line of your first message becomes the title, and Codebreu does not try again in that thread.

### Unloading Ollama Models {#ollama-unload}

Codebreu unloads the Ollama models it used when you close the app, and 30 seconds after you close the Agent Panel or the last thread using the model. A running answer finishes first. Other programs using the same model on that server have to load it again.

Otherwise, Ollama's own time limit applies, which is 5 minutes after the last request by default. To set the limit yourself, add `keep_alive` to the model in `available_models`. Codebreu then never unloads that model. Use a duration such as `"30m"`, or `-1` to keep the model loaded:

```json [settings]
{
  "language_models": {
    "ollama": {
      "available_models": [
        {
          "name": "qwen2.5-coder",
          "max_tokens": 32768,
          "keep_alive": "30m"
        }
      ]
    }
  }
}
```

### Ollama Server Connection {#ollama-server}

If your Ollama server requires a key, enter the key in the provider UI or set `OLLAMA_API_KEY`. For remote Ollama services such as Ollama Turbo, set the API URL to the remote endpoint and provide an API key.

## LM Studio {#lm-studio}

Use LM Studio for local models with Codebreu Agent, Inline Assistant, and similar model-backed Codebreu AI features.

1. Download and install [LM Studio](https://lmstudio.ai/download).
2. Download at least one model in LM Studio, or use the LM Studio CLI:

   ```sh
   lms get qwen2.5-coder-7b
   ```

3. Start the LM Studio API server:

   ```sh
   lms server start
   ```

4. In Codebreu, select an LM Studio model from the model dropdown.

If your LM Studio server requires a key, enter the key in the provider UI or set `LMSTUDIO_API_KEY`.

## Local OpenAI-Compatible Servers {#openai-compatible}

Use [OpenAI-compatible endpoints](./use-api-access.md#openai-compatible) for local or self-hosted servers that expose an OpenAI-compatible API.

## Local Edit Prediction {#edit-prediction}

Edit Prediction has its own provider setup. See [Edit Prediction](./edit-prediction.md) for local and self-hosted edit prediction options.

## Agent Path Boundaries {#agent-path-boundaries}

This page covers local models configured in Codebreu. [External Agents](./external-agents.md) and terminal CLIs may have their own local-model setup; configure those in the agent or CLI.
