#[cfg(windows)]
mod app {
    use gpui::{div, ease_in_out, font, prelude::*, px, rgb, size, Animation, AnimationExt, App, Application, Bounds, Context, FontStyle, FontWeight, Render, StyledText, StrikethroughStyle, TextRun, TitlebarOptions, UnderlineStyle, Window, WindowBounds, WindowOptions};
    use std::time::Duration;
    use serde_json::Value;
    use std::{path::PathBuf, sync::OnceLock};
    use voidcord_core::discord_router::{AccountIdentity, DiscordRouter, TokenManager};

    const BG: u32 = 0x1e1b30;       // Tauri --bg-chat
    const RAIL: u32 = 0x12101e;     // Tauri --bg-rail
    const SIDEBAR: u32 = 0x17152a;  // Tauri --bg-sidebar
    const PANEL: u32 = 0x252038;    // Tauri --bg-elevated
    const INPUT: u32 = 0x13111f;    // Tauri --bg-input
    const HOVER: u32 = 0x302b48;
    const ACCENT: u32 = 0x5865f2;
    const FG: u32 = 0xdcddde;
    const MUTED: u32 = 0x72767d;
    const DIVIDER: u32 = 0x343047;

    #[derive(Clone)]
    struct Guild { id: String, name: String }

    #[derive(Clone)]
    struct Channel { id: String, name: String, kind: u64, topic: Option<String> }

    #[derive(Clone)]
    struct Message { author: String, content: String, timestamp: String }

    #[derive(Clone)]
    struct Member { name: String, nickname: Option<String> }

    struct Account { username: String, token: String }

    pub struct DesktopShell {
        guilds: Vec<Guild>,
        channels: Vec<Channel>,
        messages: Vec<Message>,
        members: Vec<Member>,
        active_server: Option<usize>,
        active_channel: Option<usize>,
        username: String,
        loading_guilds: bool,
        loading_channels: bool,
        loading_messages: bool,
        loading_members: bool,
        started: bool,
        error: Option<String>,
        channel_error: Option<String>,
        message_error: Option<String>,
        member_error: Option<String>,
    }

    impl Default for DesktopShell {
        fn default() -> Self {
            Self {
                guilds: Vec::new(), channels: Vec::new(), messages: Vec::new(), active_server: None,
                active_channel: None, username: "Not connected".into(), members: Vec::new(),
                loading_guilds: false, loading_channels: false, loading_messages: false, loading_members: false, started: false,
                error: None, channel_error: None, message_error: None, member_error: None,
            }
        }
    }

    impl DesktopShell {
        fn load_guilds(&mut self, cx: &mut Context<Self>) {
            self.loading_guilds = true;
            self.error = None;
            cx.notify();
            cx.spawn(async move |this, cx| {
                let result = smol::unblock(fetch_guilds).await;
                let _ = this.update(cx, |this, cx| {
                    this.loading_guilds = false;
                    match result {
                        Ok((account, guilds)) => {
                            this.username = account.username;
                            this.guilds = guilds;
                            this.active_server = if this.guilds.is_empty() { None } else { Some(0) };
                            if let Some(guild_id) = this.guilds.first().map(|guild| guild.id.clone()) {
                                this.load_channels(guild_id.clone(), cx);
                                this.load_members(guild_id, cx);
                            }
                        }
                        Err(error) => {
                            this.error = Some(error);
                            this.guilds.clear();
                            this.channels.clear();
                            this.active_server = None;
                        }
                    }
                    cx.notify();
                });
            }).detach();
        }

        fn load_channels(&mut self, guild_id: String, cx: &mut Context<Self>) {
            self.loading_channels = true;
            self.channel_error = None;
            self.channels.clear();
            self.messages.clear();
            self.active_channel = None;
            self.loading_messages = false;
            self.message_error = None;
            cx.notify();
            cx.spawn(async move |this, cx| {
                let result = smol::unblock(move || fetch_channels(guild_id)).await;
                let _ = this.update(cx, |this, cx| {
                    this.loading_channels = false;
                    match result {
                        Ok(channels) => {
                            this.channels = channels;
                            this.active_channel = if this.channels.is_empty() { None } else { Some(0) };
                            if let Some(channel) = this.channels.first() {
                                if channel.kind == 0 { this.load_messages(channel.id.clone(), cx); }
                            }
                        }
                        Err(error) => this.channel_error = Some(error),
                    }
                    cx.notify();
                });
            }).detach();
        }

        fn load_members(&mut self, guild_id: String, cx: &mut Context<Self>) {
            self.loading_members = true;
            self.member_error = None;
            self.members.clear();
            cx.notify();
            cx.spawn(async move |this, cx| {
                let result = smol::unblock(move || fetch_members(guild_id)).await;
                let _ = this.update(cx, |this, cx| {
                    this.loading_members = false;
                    match result {
                        Ok(members) => this.members = members,
                        Err(error) => this.member_error = Some(error),
                    }
                    cx.notify();
                });
            }).detach();
        }

        fn load_messages(&mut self, channel_id: String, cx: &mut Context<Self>) {
            self.loading_messages = true;
            self.message_error = None;
            self.messages.clear();
            cx.notify();
            cx.spawn(async move |this, cx| {
                let result = smol::unblock(move || fetch_messages(channel_id)).await;
                let _ = this.update(cx, |this, cx| {
                    this.loading_messages = false;
                    match result {
                        Ok(messages) => this.messages = messages,
                        Err(error) => this.message_error = Some(error),
                    }
                    cx.notify();
                });
            }).detach();
        }
    }

    impl Render for DesktopShell {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if !self.started {
                self.started = true;
                self.load_guilds(cx);
            }

            let server_name = self.active_server
                .and_then(|i| self.guilds.get(i))
                .map(|g| g.name.clone())
                .unwrap_or_else(|| "Servers".into());
            let active_channel = self.active_channel.and_then(|i| self.channels.get(i));
            let channel_name = active_channel.map(|c| c.name.clone()).unwrap_or_else(|| "Select a channel".into());
            let channel_topic = active_channel.and_then(|c| c.topic.clone()).unwrap_or_default();

            let server_items = self.guilds.iter().enumerate().map(|(i, guild)| {
                server_button(guild.name.clone(), i, self.active_server == Some(i), cx)
            }).collect::<Vec<_>>();
            let channel_items = self.channels.iter().enumerate().map(|(i, channel)| {
                channel_button(channel.name.clone(), channel.kind, i, self.active_channel == Some(i), cx)
            }).collect::<Vec<_>>();
            let message_items = self.messages.iter().map(|message| message_row(message.clone())).collect::<Vec<_>>();
            let member_items = self.members.iter().map(|member| member_row(member.clone())).collect::<Vec<_>>();

            div().size_full().flex().bg(rgb(BG)).text_color(rgb(FG))
                .child(
                    div().w(px(58.0)).h_full().flex().flex_col().items_center().py_2().gap_2().bg(rgb(RAIL))
                        .child(div().w(px(40.0)).h(px(40.0)).flex().items_center().justify_center().rounded_full().bg(rgb(PANEL)).text_color(rgb(0xffffff)).text_size(px(18.0)).child("⌂"))
                        .child(div().h(px(8.0)))
                        .children(server_items)
                        .child(div().flex_1())
                        .child(div().id("account-refresh").w(px(36.0)).h(px(36.0)).flex().items_center().justify_center().rounded_full().bg(rgb(ACCENT)).text_color(rgb(0xffffff)).text_size(px(10.0)).child(initials(&self.username)).hover(|style| style.bg(rgb(0x4752c4))).on_click(cx.listener(|this, _, _, cx| this.load_guilds(cx))))
                )
                .child(
                    div().w(px(228.0)).h_full().flex().flex_col().bg(rgb(SIDEBAR))
                        .child(div().h(px(46.0)).w_full().flex().items_center().px_3().bg(rgb(SIDEBAR)).child(server_name.clone()).child(div().flex_1()).child(div().id("server-refresh").px_2().py_1().rounded_sm().text_color(rgb(MUTED)).child("↻").hover(|style| style.bg(rgb(HOVER))).on_click(cx.listener(|this, _, _, cx| { if let Some(guild) = this.active_server.and_then(|i| this.guilds.get(i)) { let id = guild.id.clone(); this.load_channels(id.clone(), cx); this.load_members(id, cx); } }))).child("⌄"))
                        .child(div().h(px(1.0)).w_full().bg(rgb(DIVIDER)))
                        .child(div().px_3().py_3().text_size(px(10.0)).text_color(rgb(MUTED)).child("TEXT CHANNELS"))
                        .when(self.loading_channels, |el| el.child(status("Loading channels…")).child(skeleton()).child(skeleton()).child(skeleton()))
                        .when(self.channel_error.is_some(), |el| el.child(status(self.channel_error.clone().unwrap_or_default())))
                        .when(!self.loading_channels && self.channels.is_empty() && self.channel_error.is_none(), |el| el.child(status("No channels to display")))
                        .children(channel_items)
                        .child(div().flex_1())
                        .child(div().h(px(1.0)).w_full().bg(rgb(DIVIDER)))
                        .child(div().h(px(48.0)).w_full().flex().items_center().px_3().gap_2().bg(rgb(PANEL))
                            .child(div().w(px(28.0)).h(px(28.0)).rounded_full().flex().items_center().justify_center().bg(rgb(ACCENT)).text_size(px(9.0)).text_color(rgb(0xffffff)).child(initials(&self.username)))
                            .child(div().flex_1().text_size(px(11.0)).text_color(rgb(FG)).child(self.username.clone()))
                            .child(div().text_size(px(12.0)).text_color(rgb(MUTED)).child("⚙")))
                )
                .child(
                    div().flex_1().h_full().flex().flex_col()
                        .child(div().h(px(46.0)).w_full().flex().items_center().px_4().bg(rgb(SIDEBAR))
                            .child(channel_icon(active_channel.map(|c| c.kind).unwrap_or(0)))
                            .child(div().w(px(8.0)))
                            .child(div().flex().flex_col().gap_1().child(channel_name.clone()).when(!channel_topic.is_empty(), |el| el.child(div().text_size(px(9.0)).text_color(rgb(MUTED)).child(channel_topic.clone()))))
                            .child(div().flex_1()).child(div().id("message-refresh").px_2().py_1().rounded_sm().text_size(px(12.0)).text_color(rgb(MUTED)).child("↻").hover(|style| style.bg(rgb(HOVER))).on_click(cx.listener(|this, _, _, cx| { if let Some(channel) = this.active_channel.and_then(|i| this.channels.get(i)) { this.load_messages(channel.id.clone(), cx); } }))).child(div().text_size(px(11.0)).text_color(rgb(MUTED)).child(self.username.clone())))
                        .child(div().h(px(1.0)).w_full().bg(rgb(DIVIDER)))
                        .child(
                            div().id("message-history").flex_1().w_full().flex().flex_col().px_5().py_4().gap_3().overflow_y_scroll()
                                .when(self.loading_guilds, |el| el.child(status("Connecting to Discord…")).child(skeleton()).child(skeleton()))
                                .when(self.error.is_some(), |el| el.child(div().text_color(rgb(0xff8b8b)).child(self.error.clone().unwrap_or_default())).child(retry_button(cx)))
                                .when(!self.loading_guilds && self.error.is_none() && self.guilds.is_empty(), |el| el.child("No Discord servers found").child(status("Sign in using the stable VoidCord client, then retry.")))
                                .when(self.loading_messages, |el| el.child(status("Loading messages…")).child(skeleton()).child(skeleton()).child(skeleton()))
                                .when(self.message_error.is_some(), |el| el.child(div().text_color(rgb(0xff8b8b)).child(self.message_error.clone().unwrap_or_default())))
                                .when(!self.loading_messages && self.message_error.is_none() && self.messages.is_empty() && !self.guilds.is_empty(), |el| el.child(status("No messages yet — start the conversation.")))
                                .children(message_items)
                        )
                        .child(div().h(px(68.0)).w_full().flex().items_center().px_4().bg(rgb(BG)).child(div().flex_1().px_4().py_3().rounded_sm().bg(rgb(INPUT)).text_size(px(13.0)).text_color(rgb(MUTED)).child(format!("Message #{}", channel_name))))
                )
                .child(
                    div().w(px(240.0)).h_full().flex().flex_col().bg(rgb(SIDEBAR))
                        .child(div().h(px(46.0)).w_full().flex().items_center().px_3().bg(rgb(SIDEBAR)).text_size(px(11.0)).text_color(rgb(MUTED)).child(format!("MEMBERS — {}", self.members.len())))
                        .child(div().h(px(1.0)).w_full().bg(rgb(DIVIDER)))
                        .child(div().px_3().py_3().text_size(px(10.0)).text_color(rgb(MUTED)).child("ONLINE — MEMBERS"))
                        .when(self.loading_members, |el| el.child(status("Loading members…")).child(skeleton()).child(skeleton()))
                        .when(self.member_error.is_some(), |el| el.child(status(self.member_error.clone().unwrap_or_default())))
                        .when(!self.loading_members && self.member_error.is_none() && self.members.is_empty(), |el| el.child(status("No members to show")))
                        .children(member_items)
                )
                .with_animation("voidcord-shell-enter", Animation::new(Duration::from_millis(280)).with_easing(ease_in_out), |element, progress| element.opacity(progress))
        }
    }

    fn discord_runtime() -> Result<&'static tokio::runtime::Runtime, String> {
        static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
        if let Some(runtime) = RUNTIME.get() {
            return Ok(runtime);
        }

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("voidcord-gpui-async")
            .build()
            .map_err(|error| format!("Could not start Discord runtime: {error}"))?;
        let _ = RUNTIME.set(runtime);
        RUNTIME
            .get()
            .ok_or_else(|| "Discord runtime initialization failed.".to_owned())
    }

    fn fetch_guilds() -> Result<(Account, Vec<Guild>), String> {
        let account = load_account()?;
        let runtime = discord_runtime()?;
        let router = DiscordRouter::new(TokenManager::default());
        let response = runtime.block_on(router.rest_with_auth(Some(&account.token), AccountIdentity::Primary, reqwest::Method::GET, "users/@me/guilds", None))
            .map_err(|e| format!("Could not load Discord servers: {e}"))?;
        let entries = response.as_array().ok_or_else(|| "Discord returned an unexpected server list.".to_owned())?;
        let guilds = entries.iter().filter_map(|item| Some(Guild {
            id: item.get("id")?.as_str()?.to_owned(),
            name: item.get("name")?.as_str()?.to_owned(),
        })).collect();
        Ok((account, guilds))
    }

    fn fetch_channels(guild_id: String) -> Result<Vec<Channel>, String> {
        let account = load_account()?;
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()
            .map_err(|e| format!("Could not start Discord runtime: {e}"))?;
        let router = DiscordRouter::new(TokenManager::default());
        let path = format!("guilds/{guild_id}/channels");
        let response = runtime.block_on(router.rest_with_auth(Some(&account.token), AccountIdentity::Primary, reqwest::Method::GET, &path, None))
            .map_err(|e| format!("Could not load channels: {e}"))?;
        let entries = response.as_array().ok_or_else(|| "Discord returned an unexpected channel list.".to_owned())?;
        let mut channels = entries.iter().filter_map(|item| Some(Channel {
            id: item.get("id")?.as_str()?.to_owned(),
            name: item.get("name")?.as_str()?.to_owned(),
            kind: item.get("type")?.as_u64()?,
            topic: item.get("topic").and_then(Value::as_str).map(str::to_owned),
        })).collect::<Vec<_>>();
        channels.sort_by_key(|channel| (channel.kind == 4, channel.kind == 2 || channel.kind == 13));
        Ok(channels)
    }

    fn fetch_members(guild_id: String) -> Result<Vec<Member>, String> {
        let account = load_account()?;
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()
            .map_err(|e| format!("Could not start Discord runtime: {e}"))?;
        let router = DiscordRouter::new(TokenManager::default());
        let path = format!("guilds/{guild_id}/members?limit=100");
        let response = runtime.block_on(router.rest_with_auth(
            Some(&account.token), AccountIdentity::ReadOnly, reqwest::Method::GET, &path, None
        )).map_err(|e| format!("Could not load server members: {e}"))?;
        let entries = response.as_array().ok_or_else(|| "Discord returned an unexpected member list.".to_owned())?;
        let mut members = entries.iter().filter_map(|item| {
            let user = item.get("user")?;
            let name = user.get("global_name").and_then(Value::as_str)
                .or_else(|| user.get("username").and_then(Value::as_str))?.to_owned();
            Some(Member { name, nickname: item.get("nick").and_then(Value::as_str).map(str::to_owned) })
        }).collect::<Vec<_>>();
        members.sort_by(|a, b| a.nickname.as_deref().unwrap_or(&a.name).to_lowercase().cmp(&b.nickname.as_deref().unwrap_or(&b.name).to_lowercase()));
        Ok(members)
    }

    fn fetch_messages(channel_id: String) -> Result<Vec<Message>, String> {
        let account = load_account()?;
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()
            .map_err(|e| format!("Could not start Discord runtime: {e}"))?;
        let router = DiscordRouter::new(TokenManager::default());
        let path = format!("channels/{channel_id}/messages?limit=50");
        let response = runtime.block_on(router.rest_with_auth(
            Some(&account.token), AccountIdentity::ReadOnly, reqwest::Method::GET, &path, None
        )).map_err(|e| format!("Could not load messages: {e}"))?;
        let entries = response.as_array().ok_or_else(|| "Discord returned an unexpected message list.".to_owned())?;
        let mut messages = entries.iter().filter_map(|item| {
            let author = item.get("author")?;
            Some(Message {
                author: author.get("global_name").and_then(Value::as_str)
                    .or_else(|| author.get("username").and_then(Value::as_str))
                    .unwrap_or("Unknown user").to_owned(),
                content: item.get("content").and_then(Value::as_str).unwrap_or("").to_owned(),
                timestamp: item.get("timestamp").and_then(Value::as_str).unwrap_or("").to_owned(),
            })
        }).collect::<Vec<_>>();
        messages.reverse();
        Ok(messages)
    }

    fn member_row(member: Member) -> impl IntoElement {
        let label = member.nickname.unwrap_or_else(|| member.name.clone());
        div().w_full().h(px(36.0)).px_3().flex().items_center().gap_2()
            .hover(|style| style.bg(rgb(HOVER)))
            .child(div().w(px(28.0)).h(px(28.0)).rounded_full().flex().items_center().justify_center().bg(rgb(PANEL)).text_size(px(9.0)).text_color(rgb(ACCENT)).child(initials(&label)))
            .child(div().flex_1().text_size(px(12.0)).text_color(rgb(FG)).child(label))
    }

    #[derive(Clone, Copy, Default)]
    struct MarkdownStyle {
        bold: bool,
        italic: bool,
        underline: bool,
        strike: bool,
        spoiler: bool,
        code: bool,
        link: bool,
    }

    fn markdown_run(text: &str, style: MarkdownStyle) -> TextRun {
        let mut face = if style.code { font("Consolas") } else { font("Inter") };
        if style.bold { face.weight = FontWeight::BOLD; }
        if style.italic { face.style = FontStyle::Italic; }
        let color = if style.link { rgb(0x00a8fc) }
            else if style.spoiler { rgb(0x252538) }
            else if style.code { rgb(0xf0b9fc) }
            else { rgb(FG) };
        TextRun {
            len: text.len(),
            font: face,
            color,
            background_color: if style.spoiler { Some(rgb(0x252538)) } else if style.code { Some(rgb(0x11101a)) } else { None },
            underline: if style.underline || style.link {
                Some(UnderlineStyle { color: Some(if style.link { rgb(0x00a8fc) } else { rgb(FG) }), thickness: px(1.0), wavy: false })
            } else { None },
            strikethrough: if style.strike {
                Some(StrikethroughStyle { color: Some(rgb(FG)), thickness: px(1.0) })
            } else { None },
        }
    }

    fn push_markdown_run(output: &mut String, runs: &mut Vec<TextRun>, value: &str, style: MarkdownStyle) {
        if value.is_empty() { return; }
        output.push_str(value);
        runs.push(markdown_run(value, style));
    }

    fn parse_discord_inline(input: &str, output: &mut String, runs: &mut Vec<TextRun>, style: MarkdownStyle, depth: usize) {
        if depth > 12 {
            push_markdown_run(output, runs, input, style);
            return;
        }
        let mut i = 0;
        while i < input.len() {
            let rest = &input[i..];

            // Backslash escapes keep Discord's markdown delimiters literal.
            if rest.starts_with('\\') {
                if let Some(next) = rest[1..].chars().next() {
                    if "*_~|`\\[]<>".contains(next) {
                        let value = next.to_string();
                        push_markdown_run(output, runs, &value, style);
                        i += 1 + next.len_utf8();
                        continue;
                    }
                }
            }

            // Links: render the label as a blue, underlined run. URLs are not executed.
            if rest.starts_with('[') {
                if let Some(label_end) = rest.find("](") {
                    if let Some(url_end) = rest[label_end + 2..].find(')') {
                        let label = &rest[1..label_end];
                        let url = &rest[label_end + 2..label_end + 2 + url_end];
                        if !url.is_empty() && !url.chars().any(char::is_whitespace) {
                            let mut link_style = style;
                            link_style.link = true;
                            parse_discord_inline(label, output, runs, link_style, depth + 1);
                            i += label_end + 2 + url_end + 1;
                            continue;
                        }
                    }
                }
            }

            // Discord user, role, channel, and timestamp tokens.
            if rest.starts_with('<') {
                if let Some(end) = rest.find('>') {
                    let token = &rest[..=end];
                    let is_reference = token.starts_with("<@") || token.starts_with("<#") || token.starts_with("<t:");
                    if is_reference {
                        let mut reference_style = style;
                        reference_style.link = true;
                        push_markdown_run(output, runs, token, reference_style);
                        i += end + 1;
                        continue;
                    }
                }
            }

            let delimiters: [(&str, u8); 8] = [
                ("***", 1), ("___", 1), ("**", 2), ("__", 3),
                ("~~", 4), ("||", 5), ("`", 6), ("*", 7),
            ];
            let mut matched = false;
            for (delimiter, kind) in delimiters {
                if !rest.starts_with(delimiter) { continue; }
                let inner_start = delimiter.len();
                if let Some(close) = rest[inner_start..].find(delimiter) {
                    if close == 0 { continue; }
                    let inner = &rest[inner_start..inner_start + close];
                    let mut nested = style;
                    match kind {
                        1 => { nested.bold = true; nested.italic = true; }
                        2 => nested.bold = true,
                        3 => nested.underline = true,
                        4 => nested.strike = true,
                        5 => nested.spoiler = true,
                        6 => nested.code = true,
                        7 => nested.italic = true,
                        _ => {}
                    }
                    if kind == 6 {
                        push_markdown_run(output, runs, inner, nested);
                    } else {
                        parse_discord_inline(inner, output, runs, nested, depth + 1);
                    }
                    i += inner_start + close + delimiter.len();
                    matched = true;
                    break;
                }
            }
            if matched { continue; }

            // Underscore italics are accepted only when they are not part of __underline__.
            if rest.starts_with('_') && !rest.starts_with("__") {
                if let Some(close) = rest[1..].find('_') {
                    let inner = &rest[1..1 + close];
                    if !inner.is_empty() {
                        let mut nested = style;
                        nested.italic = true;
                        parse_discord_inline(inner, output, runs, nested, depth + 1);
                        i += close + 2;
                        continue;
                    }
                }
            }

            let ch = rest.chars().next().expect("valid UTF-8 boundary");
            let value = ch.to_string();
            push_markdown_run(output, runs, &value, style);
            i += ch.len_utf8();
        }
    }

    fn styled_discord_text(source: &str, base: MarkdownStyle) -> StyledText {
        let mut rendered = String::new();
        let mut runs = Vec::new();
        parse_discord_inline(source, &mut rendered, &mut runs, base, 0);
        if rendered.is_empty() {
            rendered.push(' ');
            runs.push(markdown_run(" ", base));
        }
        StyledText::new(rendered).with_runs(runs)
    }

    fn discord_markdown(content: &str) -> impl IntoElement {
        let mut blocks = Vec::new();
        let mut code_lines = Vec::new();
        let mut in_code = false;
        let mut code_language = String::new();

        for line in content.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") {
                if in_code {
                    let code = code_lines.join("\n");
                    let code_style = MarkdownStyle { code: true, ..Default::default() };
                    blocks.push(div().w_full().px_3().py_2().rounded_sm().bg(rgb(0x11101a))
                        .text_size(px(12.0)).child(styled_discord_text(&code, code_style)));
                    code_lines.clear();
                    in_code = false;
                    code_language.clear();
                } else {
                    in_code = true;
                    code_language = trimmed.trim_start_matches('`').trim().to_owned();
                }
                continue;
            }
            if in_code {
                code_lines.push(line.to_owned());
                continue;
            }

            if line.trim().is_empty() {
                blocks.push(div().h(px(4.0)));
                continue;
            }

            let (body, block_kind) = if let Some(rest) = trimmed.strip_prefix(">>> ") {
                (rest.to_owned(), 2u8)
            } else if let Some(rest) = trimmed.strip_prefix("> ") {
                (rest.to_owned(), 2u8)
            } else if let Some(rest) = trimmed.strip_prefix("### ") {
                (rest.to_owned(), 3u8)
            } else if let Some(rest) = trimmed.strip_prefix("## ") {
                (rest.to_owned(), 4u8)
            } else if let Some(rest) = trimmed.strip_prefix("# ") {
                (rest.to_owned(), 5u8)
            } else if let Some(rest) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
                (format!("•  {rest}"), 1u8)
            } else if trimmed.chars().next().is_some_and(|ch| ch.is_ascii_digit()) && trimmed.contains(". ") {
                (trimmed.to_owned(), 1u8)
            } else {
                (line.to_owned(), 0u8)
            };

            let mut element = div().w_full().text_size(px(if block_kind >= 3 { 16.0 } else { 13.0 }))
                .child(styled_discord_text(&body, MarkdownStyle { bold: block_kind >= 3, ..Default::default() }));
            if block_kind == 2 {
                element = element.pl(px(10.0)).border_l_2().border_color(rgb(0x4e5058));
            }
            blocks.push(element);
        }

        if in_code {
            let code = code_lines.join("\n");
            blocks.push(div().w_full().px_3().py_2().rounded_sm().bg(rgb(0x11101a))
                .text_size(px(12.0)).child(styled_discord_text(&code, MarkdownStyle { code: true, ..Default::default() })));
        }

        div().w_full().flex().flex_col().gap_1().children(blocks)
    }

    fn message_row(message: Message) -> impl IntoElement {
        let stamp = message.timestamp.get(0..16).unwrap_or(&message.timestamp).replace('T', " ");
        let content = if message.content.is_empty() {
            div().pl(px(40.0)).text_size(px(13.0)).text_color(rgb(MUTED)).child("[Attachment or embedded message]").into_any_element()
        } else {
            div().pl(px(40.0)).child(discord_markdown(&message.content)).into_any_element()
        };
        div().w_full().flex().flex_col().gap_1().px_3().py_2().rounded_sm()
            .hover(|style| style.bg(rgb(0x25223a)))
            .child(div().flex().items_center().gap_2()
                .child(div().w(px(32.0)).h(px(32.0)).rounded_full().flex().items_center().justify_center().bg(rgb(PANEL)).text_size(px(10.0)).text_color(rgb(ACCENT)).child(initials(&message.author)))
                .child(div().flex().flex_col().gap_1().child(div().text_size(px(13.0)).text_color(rgb(FG)).child(message.author))
                .child(div().text_size(px(10.0)).text_color(rgb(MUTED)).child(stamp))))
            .child(content)
    }

    fn load_account() -> Result<Account, String> {
        let app_data = std::env::var_os("APPDATA").map(PathBuf::from)
            .ok_or_else(|| "Windows APPDATA directory is unavailable.".to_owned())?;
        let path = app_data.join("app.voidcord.desktop").join("voidcord-v1.json");
        let raw = std::fs::read_to_string(path)
            .map_err(|_| "No saved VoidCord account found. Sign in using the stable client first.".to_owned())?;
        let store: Value = serde_json::from_str(&raw).map_err(|_| "VoidCord account settings could not be read.".to_owned())?;
        let accounts = store.get("accounts").and_then(Value::as_array).ok_or_else(|| "No saved Discord accounts found.".to_owned())?;
        let active_id = store.get("active_account_id").and_then(Value::as_str);
        let selected = active_id.and_then(|id| accounts.iter().find(|a| a.pointer("/user/id").and_then(Value::as_str) == Some(id)))
            .or_else(|| accounts.iter().find(|a| a.get("role").and_then(Value::as_str) == Some("primary")))
            .or_else(|| accounts.first()).ok_or_else(|| "No saved Discord accounts found.".to_owned())?;
        let user = selected.get("user").ok_or_else(|| "Saved account metadata is incomplete.".to_owned())?;
        let id = user.get("id").and_then(Value::as_str).ok_or_else(|| "Saved account ID is missing.".to_owned())?;
        let username = user.get("global_name").and_then(Value::as_str)
            .or_else(|| user.get("username").and_then(Value::as_str)).unwrap_or("Discord account").to_owned();
        let entry = keyring::Entry::new("voidcord", &format!("discord_token_{id}"))
            .map_err(|e| format!("Could not access Windows credential storage: {e}"))?;
        let token = entry.get_password().map_err(|_| "The account token is missing from Windows Credential Manager. Sign in again in the stable client.".to_owned())?;
        Ok(Account { username, token })
    }

    fn initials(name: &str) -> String {
        name.split(|c: char| c.is_whitespace() || c == '_' || c == '-')
            .filter_map(|part| part.chars().next()).take(2).collect::<String>().to_uppercase()
    }

    fn server_button(name: String, index: usize, selected: bool, cx: &mut Context<DesktopShell>) -> impl IntoElement {
        div().id(("server", index)).w(px(40.0)).h(px(40.0)).flex().items_center().justify_center().rounded_full()
            .bg(rgb(if selected { ACCENT } else { PANEL })).text_color(rgb(FG)).text_size(px(12.0)).child(initials(&name))
            .hover(|style| style.rounded_sm().bg(rgb(if selected { 0x4752c4 } else { HOVER })))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.active_server = Some(index);
                if let Some(guild_id) = this.guilds.get(index).map(|guild| guild.id.clone()) {
                    this.load_channels(guild_id.clone(), cx);
                    this.load_members(guild_id, cx);
                }
                cx.notify();
            }))
            .with_animation(("server-entry", index), Animation::new(Duration::from_millis(220)).with_easing(ease_in_out), |element, progress| element.opacity(progress))
    }

    fn channel_icon(kind: u64) -> &'static str {
        match kind { 2 | 13 => "◖", 4 => "▾", 5 => "◉", 15 | 16 => "▤", 0 => "#", _ => "#" }
    }

    fn channel_button(name: String, kind: u64, index: usize, selected: bool, cx: &mut Context<DesktopShell>) -> impl IntoElement {
        let icon = channel_icon(kind);
        div().id(("channel", index)).w_full().h(px(34.0)).px_2().flex().items_center().rounded_sm()
            .bg(rgb(if selected { 0x302b48 } else { SIDEBAR })).text_size(px(13.0))
            .text_color(rgb(if selected { FG } else { MUTED })).child(icon).child(div().w(px(8.0))).child(name)
            .hover(|style| style.bg(rgb(HOVER)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.active_channel = Some(index);
                if let Some(channel) = this.channels.get(index) {
                    if channel.kind == 0 { this.load_messages(channel.id.clone(), cx); }
                    else { this.messages.clear(); this.message_error = Some("Message history is available for text channels.".into()); }
                }
                cx.notify();
            }))
            .with_animation(("channel-entry", index), Animation::new(Duration::from_millis(180)).with_easing(ease_in_out), |element, progress| element.opacity(progress))
    }

    fn status(message: impl Into<String>) -> impl IntoElement {
        div().px_3().py_2().text_size(px(11.0)).text_color(rgb(MUTED)).child(message.into())
    }

    fn skeleton() -> impl IntoElement {
        div().mx_3().my_1().h(px(28.0)).w(px(180.0)).rounded_sm().bg(rgb(HOVER))
            .with_animation("voidcord-loading-pulse", Animation::new(Duration::from_millis(850)).with_easing(ease_in_out), |element, progress| element.opacity(0.45 + progress * 0.55))
    }

    fn retry_button(cx: &mut Context<DesktopShell>) -> impl IntoElement {
        div().id("retry-discord").px_3().py_2().rounded_sm().bg(rgb(ACCENT)).text_color(rgb(0xffffff)).text_size(px(12.0)).child("Retry connection")
            .on_click(cx.listener(|this, _, _, cx| this.load_guilds(cx)))
    }

    pub fn run() {
        Application::new().run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);
            let titlebar = TitlebarOptions { title: Some("VoidCord".into()), ..Default::default() };
            cx.open_window(
                WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), titlebar: Some(titlebar), show: true, focus: true, ..Default::default() },
                |_, cx| cx.new(|_| DesktopShell::default()),
            ).expect("Could not open the VoidCord GPUI window");
        });
    }
}

#[cfg(windows)]
pub fn run() { app::run(); }

#[cfg(not(windows))]
pub fn run() { eprintln!("The experimental GPUI desktop shell currently targets Windows only."); }
