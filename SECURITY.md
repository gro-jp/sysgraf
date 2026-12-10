# Security

SysGraf's first release is a single-user local application, bound to loopback. Do not expose it with a public reverse proxy or tunnel. The hosted sysgraf.com service requires a separate authentication and tenant-isolation design.

CUE and Codex run as child processes. AI output is treated as untrusted source and validated before acceptance. File paths are constrained, writes require matching revisions, and requests check Host/Origin/Fetch Metadata. Browser content is inserted as text, not interpreted HTML. Local shell caching excludes APIs and mutation requests.

Codex prompts include workspace source and go through the authenticated CLI's model provider. Do not include secrets or sensitive records in architecture models. Models and backups on disk, and drafts in browser storage, are not encrypted by SysGraf.

Report security issues privately using [GitHub private vulnerability reporting](https://github.com/gro-jp/sysgraf/security/advisories/new) when enabled. If unavailable, contact the repository owner privately rather than posting exploitable details in a public issue.
