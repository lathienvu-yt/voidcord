# GPUI migration tracker

The desktop migration is incremental. Tauri and GPUI are now selectable UI backends in the same Rust application and distributable executable. Tauri remains the default until GPUI reaches feature parity. Android remains on the existing mobile branch.

## Porting rules

- Port one user-visible subsystem at a time.
- Reuse the existing Rust implementation; do not fork gateway, REST, cache, or persistence logic.
- Extract UI-independent services before connecting them to GPUI.
- Keep the Tauri implementation working until its GPUI replacement reaches parity.
- A feature is not "ported" until its loading, empty, error, reconnect, and persistence states are covered.

## Feature status

| Feature | GPUI status | Notes |
| --- | --- | --- |
| Native window and app shell | Prototype + motion | GPUI is embedded as an optional UI backend in the Tauri executable; native entrance and animated loading placeholders |
| Shared Discord networking core | Extracted foundation | Existing `DiscordRouter` is now exposed through `voidcord-core`; both Tauri and GPUI depend on the same implementation |
| Server rail | Live data foundation | Loads the active saved account and renders real guild initials; selecting a server fetches its channels |
| Guild/channel selection | Live data foundation | Fetches guilds and channel lists through the shared DiscordRouter; selection is session-local |
| Channel list | Live data foundation | Fetches real guild channels and handles loading, empty, and error states |
| Message history | Initial REST slice | Loads the latest 50 text-channel messages through the shared DiscordRouter; loading, empty, and error states are rendered. Pagination and gateway updates remain pending |
| Guild member sidebar | Initial REST slice | Loads up to 100 members for the selected guild, displays nicknames/global names, and includes loading, empty, and error states |
| Channel metadata and type cues | Initial UI pass | Shows channel topic in the main header and distinguishes text, voice, category, announcement, and forum-style channels in navigation |
| Native refresh controls | Initial interaction pass | Refreshes the selected server's channels and member list, reloads the active text channel's message history, and retries the saved-account guild load from the account avatar |
| Message composer | Not started | Add a native GPUI input and route sends through the shared DiscordRouter |
| Gateway events | Not started | Must consume the existing gateway; no second gateway |
| Notifications and unread state | Not started | Preserve existing read-state semantics |
| Settings | Not started | Reuse settings persistence and proto serialization |
| RPC / presence | Not started | Reuse existing RPC and presence services |
| Voice / screenshare | Not started | Keep current implementation until dedicated parity work |
| Mobile / Android | Unchanged | Remains on `feat/mobile-client` |

## Account and navigation slice (implemented foundation)

- Reads `accounts` and `active_account_id` from the existing `voidcord-v1.json` settings store in the Windows app-data directory.
- Retrieves the selected account credential from the same Windows keyring service and key naming convention as Tauri (`voidcord` / `discord_token_<user id>`). Raw credentials are not read from the JSON store.
- Uses the shared `DiscordRouter` to fetch `/users/@me/guilds` and `guilds/{id}/channels`; it does not start a second gateway.
- Displays account/guild loading, channel loading, empty, error, and retry states.
- Adds a native shell entrance fade and animated loading placeholders. This is an initial motion pass, not yet a complete reduced-motion system.
- Loads the latest 50 messages for selected text channels through `DiscordRouter`, renders author/content/timestamp rows, and reports loading, empty, and error states.
- Loads up to 100 guild members for the selected server through `DiscordRouter`; renders member initials and nicknames/global names in the right sidebar with loading, empty, and error states.
- Uses channel type cues in the channel list and displays the selected channel topic in the main header when Discord provides one.

## Next slice: messages and gateway events

1. Finish the native message composer and send flow using the existing REST behavior.
2. Add older-message pagination and consume existing gateway message events without starting another gateway.
3. Add account switching and refresh without duplicating token persistence.

## Standalone launch

From the repository root:

```powershell
npm run gpui:experimental
```

Stable mode remains the default:

```powershell
npm run tauri dev
```

The GPUI command builds `gpui-desktop` directly and does not compile the Tauri desktop crate. Tauri remains available as the stable client while the native implementation is brought to parity. No mobile target is switched.


## Full desktop parity checklist

The native shell is not a complete replacement yet. These groups must be migrated and regression-tested before the Tauri desktop UI can be retired:

| Subsystem | Required native coverage | Status |
| --- | --- | --- |
| Account lifecycle | Password login, MFA, token/keyring storage, account switching, logout, multi-account roles | Not started |
| Navigation | Guilds, folders, DMs, group DMs, channel categories, threads, forums, unread state, search/quick switcher | Partial: guild/channel navigation |
| Messages | Markdown, embeds, components, attachments, reactions, edit/delete, reply/forward, polls, pagination, optimistic updates | Partial: basic REST history |
| Gateway | Existing gateway lifecycle, reconnect/resume, message/presence/member/typing/voice events, IPC consumers | Not started |
| Members and profiles | Member list/search, profiles, roles, relationships, ignore/block, user context actions | Partial: basic member list |
| Friends and DMs | Friend requests, message requests, DM creation, group DM management, notifications | Not started |
| Server administration | Guild settings, channel/role/member moderation, invites, join/create, verification and screening | Not started |
| Settings | Client settings, Discord settings/proto sync, themes, privacy, notification preferences, guild folders | Not started |
| Media and uploads | File picker, upload limits, image/video/audio viewers, media archive, drag/drop | Not started |
| Voice and sharing | Voice gateway, device selection, controls, screen sources, screenshare, reconnect and teardown | Not started |
| Presence and RPC | Custom status, game detection/activity, RPC listener and application state | Not started |
| Local data | RocksDB cache, migration, drafts, deleted/edited message logs, export/import `.vcc`, ReplayCore | Not started |
| Checkpoint and discovery | Checkpoint recap/loot, Quests, Store, connected accounts | Not started |
| Extensions and reviews | Plugin Hub, ReviewDB badges/reviews, plugin settings | Not started |
| Safety and reporting | Safety Hub, report reasons/flow, notification center, member verification UX | Not started |
| Native integration | Single-instance behavior, menus, logs/console, OS notifications, startup/update packaging | Not started |

A subsystem only moves to complete after its empty/loading/error states, persistence, permission handling, reconnect behavior, and keyboard/accessibility interactions are covered. Keep the Tauri implementation intact until the entire matrix is complete and the native executable has passed real-device regression testing.
