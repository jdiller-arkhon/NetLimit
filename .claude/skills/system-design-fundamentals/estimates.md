# Quick estimates
- 1 day ≈ 86,400 s ≈ 1e5 s. 1M req/day ≈ 12 rps avg; peak ≈ 3–10× avg.
- Postgres on a modest instance: thousands of simple indexed queries/s; single-row writes low thousands/s. Measure before assuming.
- Latency ladder: L1 ~1ns; RAM ~100ns; SSD random read ~100µs; same-region network RTT ~0.5–1ms; cross-continent ~100–150ms.
- Storage: rows × avg row bytes × (1 + index overhead ~0.5–1×) × replicas.
- Availability: 99.9% = 43.8 min/month downtime; 99.99% = 4.4 min/month.
