[English](PAPER.md) | [Português](PAPER.pt.md) | [Español](PAPER.es.md)

---

# Sincronização Distribuída de Contexto: Benchmarks de Blockchain Multi-Linguagem

## 1. Resumo
Este documento detalha as descobertas da nossa rede de sincronização distribuída de contexto em prova de conceito (POC). Criamos uma rede simulada de 5 agentes desenvolvedores autônomos, cada um com 10 arquivos de habilidade exclusivos (markdown). Implementamos três motores de sincronização em Python, Go e Rust. Todos os três utilizam um Master Node central, mecanismo de blockchain Proof-of-Work (PoW) apenas de adição e Protobuf para compressão de dados.

## 2. Metodologia
- **Agentes:** 5 agentes simulados (`alice`, `bob`, `charlie`, `dave`, `eve`).
- **Contexto:** 11 arquivos por agente (1 identidade, 10 de habilidades) com simulações.
- **Protocolo:** O esquema `schemas/context_sync.proto` foi seguido estritamente.
- **Proof of Stake (PoS):** A dificuldade (PoW) é inversamente proporcional à autoridade base do agente.

## 3. Resultados (Análise Granular)

Os benchmarks capturam o ciclo de vida completo de 5 agentes seguidos.

### Fase 1: Eficiência de Armazenamento

| Linguagem | Tamanho da Blockchain (bytes) | Estratégia de Compressão |
|-----------|-------------------------------|--------------------------|
| **Python**  | 3,881                         | Protobuf + Hashing MD5 |
| **Go**      | 3,882                         | Protobuf + Hashing MD5 |
| **Rust**    | 4,234                         | Protobuf + Hashing SHA256 |

### Fase 2: Velocidade de Execução (Por Etapa)

| Linguagem | Leitura FS & Diff | Mineração PoW | Validação (Master) | Protobuf I/O | **Tempo Total** |
|-----------|-------------------|---------------|--------------------|--------------|-----------------|
| **Python**  | 0.0057s           | 0.3164s       | 0.0001s            | 0.0003s      | **0.3225s**     |
| **Go**      | 0.0038s           | 0.3982s       | 0.0000s            | 0.0007s      | **0.4020s**     |
| **Rust**    | 0.0038s           | 0.1980s       | 0.0000s            | 0.0005s      | **0.2019s**     |

> [!TIP]
> O Rust superou Python e Go no tempo total (~0.20s), principalmente por conta da extrema otimização de CPU nos loops da mineração de PoW.

## 4. Análise
Ao converter markdown para carga binária via Protobuf, evitamos o inchaço típico do JSON. Rust e Golang foram extremamente eficientes na leitura de dados do disco. O sistema provou que agentes com mais "autoridade" validam a rede de contexto mais rapidamente, ajudando a atualizar os metadados da empresa.
