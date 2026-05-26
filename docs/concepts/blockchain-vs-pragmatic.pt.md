[English](blockchain-vs-pragmatic.md) | [Português](blockchain-vs-pragmatic.pt.md) | [Español](blockchain-vs-pragmatic.es.md)

---

# Sincronização Centralizada vs Distribuída

O projeto assume inicialmente um modelo de sincronização centralizado onde um único repositório atua como a fonte canônica da verdade.

**Vantagens:** arquitetura mais simples, governança facilitada, menor custo de infraestrutura, depuração fácil, integração simplificada.
**Desvantagens:** dependência de uma autoridade central, limitações de escalabilidade, possíveis gargalos, suposições de confiança.

Conforme o número de agentes, contribuidores, serviços e organizações aumenta, a sincronização se torna mais difícil. Neste ponto, conceitos descentralizados tornam-se atraentes.

## Por que Blockchain entrou na conversa

O Blockchain aborda conceitualmente os principais problemas de sincronização:
1. **Integridade do Contexto:** Como os agentes podem verificar que o contexto não foi adulterado?
2. **Confiança na Sincronização:** Como nós distribuídos podem confiar no estado mais recente?
3. **Contribuição Distribuída:** Como múltiplos sistemas independentes podem contribuir de forma segura?
4. **Rastreabilidade:** Como cada mutação de contexto pode permanecer auditável?
5. **Consenso:** Como os agentes podem concordar sobre o estado organizacional válido?

## Blockchain pode ser Excessivo

Uma constatação fundamental da engenharia é que o blockchain introduz uma enorme complexidade. Potenciais desvantagens incluem latência, sobrecarga de armazenamento, custos de consenso distribuído, complexidade operacional, ineficiência computacional, depuração difícil e desafios de governança.

## Uma Interpretação Mais Pragmática

O projeto pode ser visto como **"Git + Validação de Contexto Distribuída"** em vez de um blockchain tradicional. O objetivo não é especulação, tokens ou mineração, mas sim integridade, consistência, sincronização, reprodutibilidade e confiança contextual.

Abordagens leves em potencial incluem:
- commits assinados
- logs contínuos (append-only)
- hashes criptográficos
- árvores de Merkle (Merkle trees)
- snapshots distribuídos
- relógios vetoriais (vector clocks)
- event sourcing
- CRDTs
- transformações operacionais
