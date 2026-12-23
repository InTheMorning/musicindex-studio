> Archived: superseded by [ADR 0365](../../adr/0365-file-host-connectors.md) on 2026-12-23. ADR 0365 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0006: Connectors And The v1 Set

- Status: Superseded by ADR 0365
- Date: 2026-10-22
- Owner: operator
- Changed by: [ADR 0293](../../adr/0293-a-file-host-for-an-upload-by-hand.md) items 1 to 5, on 2026-12-03. The set of connectors gets the kind `manual` for an upload by hand.

## Context

Studio writes feeds on the hosts of the artist.
The research shows known write paths only for some hosts.
Wavlake hosts approximately 88% of the index, but the research found no write API for it.
Castopod makes its feed from its database, so it cannot accept a feed file.
The research is in [the baseline research note](../../research/2026-10-22-studio-baseline-research.md).

## Decision

1. A connector is a core module that reads and writes the files of one host type. The files are feed files, audio and art ([ADR 0299](../../adr/0299-feed-moves-and-retirement.md) items 1 to 4).
2. Each connector can:
   - read a file and give a version marker, such as an ETag, a hash or a commit.
   - write a file only if the version marker has not changed.
   - give the public URL of a file.
   - list the files of the host ([ADR 0019](0019-select-a-feed-from-the-host.md)).
3. The v1 connectors are:
   - a local folder, and a remote folder through SFTP.
   - object storage through the S3 API, which includes Cloudflare R2.
   - Git-based pages, such as GitHub Pages and Codeberg Pages.
   - Nostr hosts: Blossom and nsite.
   - the optional self-hosted file host that Studio sets up ([ADR 0299](../../adr/0299-feed-moves-and-retirement.md) item 2).
4. MSP 2.0 hosting is not a v1 connector.
5. A host without researched write access has no connector. Its feeds are read-only in Studio.

## Alternatives Considered

- One generic HTTP PUT connector for all hosts. Rejected: each host has a different authentication and version method.
- An MSP 2.0 hosting connector in v1. Rejected by the operator.

## Consequences

- A Blossom upload makes a new hash for each version. The Nostr connector must update the stable pointer event after each upload.
- Each new connector needs research of its write path before a design.

## Invariants

- A connector does not write when the version marker has changed. It reports a conflict.
- A connector gets its secrets from the vault only. It does not store them.
