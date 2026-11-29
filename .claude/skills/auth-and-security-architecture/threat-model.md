# STRIDE quick sheet
| Threat | Question | Typical mitigation |
|---|---|---|
| Spoofing | Can someone pretend to be a user/service? | strong authn, MFA, signed webhooks |
| Tampering | Can data be modified in transit/at rest? | TLS, integrity checks, authz on writes |
| Repudiation | Can actions be denied? | audit log (who/what/when) |
| Information disclosure | Can data leak? | authz, encryption, minimal responses, no verbose errors |
| Denial of service | Can it be exhausted? | rate limits, quotas, timeouts, size limits |
| Elevation of privilege | Can a user gain rights? | deny-by-default, server-side checks, least privilege |

Output: table of threat → likelihood/impact → mitigation → test.
