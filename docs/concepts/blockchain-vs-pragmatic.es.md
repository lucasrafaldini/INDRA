[English](blockchain-vs-pragmatic.md) | [Português](blockchain-vs-pragmatic.pt.md) | [Español](blockchain-vs-pragmatic.es.md)

---

# Sincronización Centralizada vs Distribuida

El proyecto asume inicialmente un modelo de sincronización centralizado donde un solo repositorio actúa como la fuente canónica de la verdad.

**Ventajas:** arquitectura más simple, gobernanza facilitada, menor costo de infraestructura, depuración fácil, integración simplificada.
**Desventajas:** dependencia de una autoridad central, limitaciones de escalabilidad, posibles cuellos de botella, suposiciones de confianza.

A medida que aumenta el número de agentes, contribuyentes, servicios y organizaciones, la sincronización se vuelve más difícil. En este punto, los conceptos descentralizados se vuelven atractivos.

## ¿Por qué Blockchain entró en la conversación?

Blockchain aborda conceptualmente los problemas clave de sincronización:
1. **Integridad del Contexto:** ¿Cómo pueden verificar los agentes que el contexto no ha sido alterado?
2. **Confianza de Sincronización:** ¿Cómo pueden confiar los nodos distribuidos en el último estado?
3. **Contribución Distribuida:** ¿Cómo pueden contribuir de forma segura múltiples sistemas independientes?
4. **Trazabilidad:** ¿Cómo puede cada mutación de contexto permanecer auditable?
5. **Consenso:** ¿Cómo pueden acordar los agentes el estado organizacional válido?

## Blockchain puede ser Excesivo

Una constatación fundamental de ingeniería es que blockchain introduce una enorme complejidad. Los posibles inconvenientes incluyen latencia, sobrecarga de almacenamiento, costos de consenso distribuido, complejidad operativa, ineficiencia computacional, depuración difícil y desafíos de gobernanza.

## Una Interpretación Más Pragmática

El proyecto puede verse como **"Git + Validación de Contexto Distribuida"** en lugar de un blockchain tradicional. El objetivo no es la especulación, los tokens o la minería, sino la integridad, la consistencia, la sincronización, la reproducibilidad y la confianza contextual.

Los posibles enfoques ligeros incluyen:
- commits firmados
- registros de solo adición (append-only logs)
- hashes criptográficos
- árboles de Merkle
- snapshots distribuidos
- relojes vectoriales
- event sourcing
- CRDTs
- transformaciones operativas
