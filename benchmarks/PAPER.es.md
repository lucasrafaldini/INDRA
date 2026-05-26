[English](PAPER.md) | [Português](PAPER.pt.md) | [Español](PAPER.es.md)

---

# Sincronización de Contexto Distribuida: Benchmarks de Blockchain Multilenguaje

## 1. Resumen
Este documento detalla los hallazgos de nuestra red de sincronización de contexto distribuida de prueba de concepto (POC). Creamos una red simulada de 5 agentes desarrolladores autónomos, cada uno con 10 archivos de habilidad únicos (markdown). Implementamos tres motores de sincronización en Python, Go y Rust. Los tres utilizan un Master Node central, mecanismo de blockchain Proof-of-Work (PoW) de solo adición y Protobuf para la compresión de datos.

## 2. Metodología
- **Agentes:** 5 agentes simulados (`alice`, `bob`, `charlie`, `dave`, `eve`).
- **Contexto:** 11 archivos por agente (1 identidad, 10 de habilidades) con simulaciones.
- **Protocolo:** El esquema `schemas/context_sync.proto` se siguió estrictamente.
- **Proof of Stake (PoS):** La dificultad (PoW) es inversamente proporcional a la autoridad base del agente.

## 3. Resultados (Análisis Granular)

Los benchmarks capturan el ciclo de vida completo de 5 agentes seguidos.

### Fase 1: Eficiencia de Almacenamiento

| Lenguaje | Tamaño de la Blockchain (bytes) | Estrategia de Compresión |
|----------|---------------------------------|--------------------------|
| **Python** | 3,881                         | Protobuf + Hashing MD5 |
| **Go**     | 3,882                         | Protobuf + Hashing MD5 |
| **Rust**   | 4,234                         | Protobuf + Hashing SHA256 |

### Fase 2: Velocidad de Ejecución (Por Etapa)

| Lenguaje | Lectura FS & Diff | Minería PoW | Validación (Master) | Protobuf I/O | **Tiempo Total** |
|----------|-------------------|-------------|---------------------|--------------|------------------|
| **Python** | 0.0057s           | 0.3164s     | 0.0001s             | 0.0003s      | **0.3225s**      |
| **Go**     | 0.0038s           | 0.3982s     | 0.0000s             | 0.0007s      | **0.4020s**      |
| **Rust**   | 0.0038s           | 0.1980s     | 0.0000s             | 0.0005s      | **0.2019s**      |

> [!TIP]
> Rust superó a Python y Go en el tiempo total (~0.20s), principalmente debido a la extrema optimización de CPU en los bucles de minería de PoW.

## 4. Análisis
Al convertir markdown a carga binaria a través de Protobuf, evitamos la sobrecarga típica de JSON. Rust y Golang fueron extremadamente eficientes en la lectura de datos del disco. El sistema demostró que los agentes con más "autoridad" validan la red de contexto más rápidamente, ayudando a actualizar los metadatos de la empresa.
