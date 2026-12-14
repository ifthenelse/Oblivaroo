# Intent: Oblivaroo

Durable statement of intent. It is not a requirements backlog.

## Business problem
Exercising privacy rights (GDPR, CCPA) against hundreds of data brokers is slow, repetitive and legally fiddly. Commercial services (Incogni, DeleteMe) do it for a fee but are closed, centralised and hold the user's identity data. Individuals, families and organizations who want control of their own data have no mature, self-hostable, auditable option.

## Intended outcomes
- A self-hosted, open source engine that finds exposures and sends, tracks, chases and evidences removal requests on behalf of one or many people.
- Data sovereignty: identity data and mailbox credentials stay in an encrypted vault on infrastructure the user controls.
- A community-maintained, versioned catalogue of broker playbooks, since integration upkeep is the dominant cost.
- Runs comfortably on a Raspberry Pi 4B in a container.

## Non-goals
- No hosted SaaS operated by the project; no billing.
- No guarantee of removal, and no claim that a request equals a verified deletion.
- Not a PEC provider or a general email client.
- AI is optional; the core never depends on an LLM.

## Success measures
| Measure | Target | Source |
| --- | --- | --- |
| Core RAM (idle / working) | <= 20 MB / <= 64 MB | benchmarks in CI on ARM64 |
| Catalogue coverage with working playbooks | grows release over release; tracked per jurisdiction | `docs/datasets.md`, registry |
| Requests with full evidence trail (sent, received, answered) | 100% | audit log |
| Security | no open critical/high advisories; threat model reviewed each minor release | GitHub advisories, `docs/security/` |

## Accountable owners
- Andrea Collet: project owner and maintainer
