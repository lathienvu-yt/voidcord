import React, { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Activity, CalendarDays, Clock3, Gamepad2, Loader2, MessageSquare,
  RefreshCw, Sparkles, Trophy, Users, Crown, Globe2, Shirt,
} from "lucide-react";

type UserSummary = {
  id?: string;
  username?: string;
  global_name?: string;
  avatar?: string | null;
};
type Guild = {
  id?: string;
  name?: string;
  icon?: string | null;
  description?: string | null;
  features?: string[];
};
type GuildActivity = {
  num_messages_sent?: number;
  num_voice_minutes?: number;
  num_days_interacted?: number;
  num_days_interacted_percentile?: number;
  guild?: Guild;
};
type Game = {
  id?: string;
  name?: string;
  icon_hash?: string | null;
  banner_hash?: string | null;
  cover_image_hash?: string | null;
};
type GameActivity = { num_sessions?: number; game?: Game };
type Checkpoint = {
  character?: Record<string, number>;
  stats?: {
    voice?: { total_voice_minutes?: number; total_voice_minutes_percentile?: number };
    messages?: { num_messages_sent?: number; num_messages_sent_percentile?: number };
    guilds?: { guilds?: GuildActivity[] };
    emojis?: { num_emojis_sent?: number; num_emojis_sent_percentile?: number; emojis?: Array<{ id?: string; name?: string; animated?: boolean }> };
    games?: { total_games_played?: number; total_games_played_percentile?: number; games?: GameActivity[]; total_days_played?: number; total_days_played_percentile?: number };
    sidekick?: { user?: UserSummary; num_messages_sent?: number; num_voice_minutes?: number };
    users?: Array<{ user?: UserSummary }>;
    power?: { power_level?: number; power_level_percentile?: number };
  };
  global_stats?: {
    voice?: { peak_hour_utc?: number };
    messages?: { num_words_sent?: number };
    guilds?: { guilds_by_members?: Array<{ guild?: Guild }> };
    emojis?: { num_emojis_sent?: number; num_reactions_added?: number; emojis?: Array<{ emoji?: { name?: string } }> };
    games?: {
      games_by_players?: Array<{ game?: Game }>;
      new_games_by_players?: Array<{ game?: Game }>;
      indie_games_by_players?: Array<{ game?: Game }>;
      games_by_stream_watch_minutes?: Array<{ game?: Game }>;
      games_by_coplay_users?: Array<{ game?: Game }>;
      num_users_played_every_day?: number;
    };
  };
  availability?: string;
  compact_assets?: boolean;
};

const number = (value?: number | null) =>
  typeof value === "number" && Number.isFinite(value)
    ? new Intl.NumberFormat().format(value)
    : "—";
const percentile = (value?: number | null) =>
  typeof value === "number" && Number.isFinite(value) ? `${value.toFixed(1)}%` : "—";
const displayUser = (user?: UserSummary) => user?.global_name || user?.username || "Discord user";

function StatCard({ icon, value, label, detail }: {
  icon: React.ReactNode; value: string; label: string; detail?: string;
}) {
  return (
    <article className="quest-store-card">
      <div className="quest-store-card-icon">{icon}</div>
      <div className="quest-store-card-body">
        <strong>{value}</strong><span>{label}</span>
        {detail && <small>{detail}</small>}
      </div>
    </article>
  );
}

export default function CheckpointPanel() {
  const [checkpoint, setCheckpoint] = useState<Checkpoint | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const load = useCallback(async () => {
    setBusy(true);
    setError("");
    try {
      const result = await invoke<Checkpoint>("get_checkpoint");
      setCheckpoint(result || {});
    } catch (reason) {
      setError(String(reason).replace(/^Error: /, ""));
      setCheckpoint(null);
    } finally {
      setBusy(false);
    }
  }, []);

  useEffect(() => { void load(); }, [load]);

  const stats = checkpoint?.stats;
  const global = checkpoint?.global_stats;
  const guilds = stats?.guilds?.guilds || [];
  const games = stats?.games?.games || [];
  const sidekick = stats?.sidekick;
  const globalGames = global?.games?.games_by_players || [];
  const globalEmojis = global?.emojis?.emojis || [];
  const characterSlots = Object.entries(checkpoint?.character || {});

  return (
    <section className="directory-area quest-store-area checkpoint-area">
      <header className="directory-header">
        <div><h2><Sparkles size={20} /> Your Discord Checkpoint</h2><p>Your yearly activity recap, fetched directly from Discord.</p></div>
        <button className="directory-add-button" onClick={() => void load()} disabled={busy}>
          <RefreshCw size={14} /> Refresh
        </button>
      </header>
      {busy && <div className="directory-empty"><Loader2 size={18} className="spinning" /> Loading your checkpoint…</div>}
      {error && <div className="directory-error" role="alert">{error}</div>}
      {!busy && !error && !checkpoint && <div className="directory-empty">No checkpoint data is available for this account.</div>}
      {checkpoint && !busy && (
        <>
          <div className="checkpoint-hero">
            <div>
              <span className="checkpoint-eyebrow">YOUR YEAR IN DISCORD</span>
              <strong>{number(stats?.power?.power_level)} <small>Power level</small></strong>
              <span>Activity percentile: {percentile(stats?.power?.power_level_percentile)}</span>
              <small>Data availability: {checkpoint.availability || "Not provided"}</small>
            </div>
            <div className="checkpoint-hero-mark"><Sparkles size={42} /></div>
          </div>

          <div className="quest-store-grid checkpoint-stats">
            <StatCard icon={<MessageSquare size={20} />} value={number(stats?.messages?.num_messages_sent)} label="Messages sent" detail={`Global percentile: ${percentile(stats?.messages?.num_messages_sent_percentile)}`} />
            <StatCard icon={<Clock3 size={20} />} value={number(stats?.voice?.total_voice_minutes)} label="Voice minutes" detail={`Global percentile: ${percentile(stats?.voice?.total_voice_minutes_percentile)}`} />
            <StatCard icon={<Activity size={20} />} value={number(stats?.emojis?.num_emojis_sent)} label="Emoji uses" detail={`Global percentile: ${percentile(stats?.emojis?.num_emojis_sent_percentile)}`} />
            <StatCard icon={<Gamepad2 size={20} />} value={number(stats?.games?.total_games_played)} label="Games played" detail={`${number(stats?.games?.total_days_played)} days active · ${percentile(stats?.games?.total_days_played_percentile)} percentile`} />
            <StatCard icon={<Users size={20} />} value={number(guilds.length)} label="Servers with activity" detail="Servers included in your personal recap" />
            <StatCard icon={<Trophy size={20} />} value={number(stats?.power?.power_level_percentile)} label="Power percentile" detail="Compared with other Discord users" />
          </div>

          {guilds.length > 0 && (
            <section className="checkpoint-section">
              <h3><Users size={16} /> Your server activity</h3>
              <div className="quest-store-grid">
                {guilds.map((entry, index) => (
                  <article className="quest-store-card" key={entry.guild?.id || index}>
                    <div className="quest-store-card-body">
                      <strong>{entry.guild?.name || "Server"}</strong>
                      <small>{number(entry.num_messages_sent)} messages · {number(entry.num_voice_minutes)} voice minutes</small>
                      <small>{number(entry.num_days_interacted)} active days · {percentile(entry.num_days_interacted_percentile)} percentile</small>
                    </div>
                  </article>
                ))}
              </div>
            </section>
          )}

          {games.length > 0 && (
            <section className="checkpoint-section">
              <h3><Gamepad2 size={16} /> Games you played</h3>
              <div className="quest-store-grid">
                {games.map((entry, index) => (
                  <article className="quest-store-card" key={entry.game?.id || index}>
                    <div className="quest-store-card-body">
                      <strong>{entry.game?.name || "Unknown game"}</strong>
                      <small>{number(entry.num_sessions)} {entry.num_sessions === 1 ? "session" : "sessions"}</small>
                    </div>
                  </article>
                ))}
              </div>
            </section>
          )}

          {stats?.emojis?.emojis?.length ? (
            <section className="checkpoint-section">
              <h3><Activity size={16} /> Your top emojis</h3>
              <div className="checkpoint-chip-list">
                {stats.emojis.emojis.map((emoji, index) => <span className="checkpoint-chip" key={emoji.id || emoji.name || index}>{emoji.name || "Emoji"}</span>)}
              </div>
            </section>
          ) : null}

          {sidekick?.user && (
            <section className="checkpoint-section">
              <h3><Users size={16} /> Your sidekick</h3>
              <article className="quest-store-card">
                <div className="quest-store-card-body">
                  <strong>{displayUser(sidekick.user)}</strong>
                  <small>{number(sidekick.num_messages_sent)} messages · {number(sidekick.num_voice_minutes)} voice minutes</small>
                </div>
              </article>
            </section>
          )}

          {stats?.users?.length ? (
            <section className="checkpoint-section">
              <h3><Users size={16} /> People in your recap</h3>
              <div className="checkpoint-chip-list">
                {stats.users.map((entry, index) => <span className="checkpoint-chip" key={entry.user?.id || index}>{displayUser(entry.user)}</span>)}
              </div>
            </section>
          ) : null}

          {characterSlots.length > 0 && (
            <section className="checkpoint-section">
              <h3><Shirt size={16} /> Checkpoint character</h3>
              <div className="checkpoint-chip-list">
                {characterSlots.map(([slot, itemId]) => <span className="checkpoint-chip" key={slot}>{slot}: {itemId}</span>)}
              </div>
            </section>
          )}

          {global && (
            <section className="checkpoint-section">
              <h3><Globe2 size={16} /> Discord-wide stats</h3>
              <div className="quest-store-grid checkpoint-stats">
                <StatCard icon={<MessageSquare size={20} />} value={number(global.messages?.num_words_sent)} label="Words sent globally" />
                <StatCard icon={<Activity size={20} />} value={number(global.emojis?.num_emojis_sent)} label="Emoji uses globally" detail={`${number(global.emojis?.num_reactions_added)} reactions added`} />
                <StatCard icon={<Gamepad2 size={20} />} value={number(global.games?.num_users_played_every_day)} label="Users playing daily" />
                <StatCard icon={<Clock3 size={20} />} value={global.voice?.peak_hour_utc == null ? "—" : `${global.voice.peak_hour_utc}:00 UTC`} label="Global voice peak hour" />
              </div>
              {globalGames.length > 0 && (
                <div className="checkpoint-section">
                  <h3><Crown size={16} /> Popular games</h3>
                  <div className="checkpoint-chip-list">
                    {globalGames.map((entry, index) => <span className="checkpoint-chip" key={entry.game?.id || index}>{entry.game?.name || "Game"}</span>)}
                  </div>
                </div>
              )}
              {globalEmojis.length > 0 && (
                <div className="checkpoint-section">
                  <h3><Activity size={16} /> Popular emojis</h3>
                  <div className="checkpoint-chip-list">
                    {globalEmojis.map((entry, index) => <span className="checkpoint-chip" key={entry.emoji?.name || index}>{entry.emoji?.name || "Emoji"}</span>)}
                  </div>
                </div>
              )}
            </section>
          )}

          <p className="checkpoint-footnote"><CalendarDays size={13} /> Values and rankings are returned by Discord. Missing fields are shown as unavailable. {checkpoint.compact_assets ? "Compact assets are enabled." : ""}</p>
        </>
      )}
    </section>
  );
}
