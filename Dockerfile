# Production Dockerfile for Hugging Face Spaces (Free Tier: 2 vCPU, 16 GB RAM, port 7860)
# Runs BOTH the Rust static server (Bevy 0.15 WASM) AND local llama-server (Qwen2.5-0.5B-Instruct).

FROM ubuntu:24.04

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl tar libgomp1 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# 1. Install prebuilt llama-server binary
RUN mkdir -p /app/llama && \
    curl -fsSL "https://github.com/ggml-org/llama.cpp/releases/download/b12921/llama-b12921-bin-ubuntu-x64.tar.gz" \
    | tar -xz --strip-components=1 -C /app/llama

# 2. Download lightweight Qwen2.5-0.5B-Instruct Q4_K_M GGUF model (~469 MB)
RUN mkdir -p /app/models && \
    curl -fsSL "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/qwen2.5-0.5b-instruct-q4_k_m.gguf" \
    -o /app/models/qwen2.5-0.5b-instruct-q4_k_m.gguf

# 3. Copy prebuilt Rust server binary and Bevy WASM web bundle
COPY web /app/web
COPY worldbox-server /app/worldbox-server
RUN chmod +x /app/worldbox-server

# Hugging Face Spaces expects port 7860
ENV PORT=7860
ENV LLAMA_ADDR=127.0.0.1:8081
EXPOSE 7860

CMD ["/bin/sh", "-c", "/app/llama/llama-server -m /app/models/qwen2.5-0.5b-instruct-q4_k_m.gguf --host 127.0.0.1 --port 8081 --ctx-size 512 --threads 2 --log-disable & exec /app/worldbox-server /app/web"]
