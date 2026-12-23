<script lang="ts">
  import BrandIcon from "../components/BrandIcon.svelte";
  import Cover from "../components/Cover.svelte";
  import PlayButton from "../components/PlayButton.svelte";
  import { fileUrl } from "../lib/api";
  import { arrive, leave } from "../lib/motion.svelte";
  import { formatLastPlayed, formatPlaytime, storeNames } from "../lib/format";
  import { app, lastPlayed, openGame, visibleGames } from "../lib/state.svelte";

  let { onfeature }: { onfeature: (id: string | null) => void } = $props();

  const FEATURED = 6;
  let index = $state(0);
  let shot = $state<string | null>(null);
  let direction = $state(1);

  const games = $derived(visibleGames());
  const featured = $derived(games.slice(0, FEATURED));
  const game = $derived(featured[Math.min(index, featured.length - 1)]);
  const others = $derived(games.filter((item) => item.id !== game?.id).slice(0, 7));
  const art = $derived(game ? app.art[game.id] : undefined);
  const hero = $derived(fileUrl(shot ?? art?.hero ?? art?.header, app.artRevision));
  const backdrop = $derived(fileUrl(art?.hero ?? art?.header ?? art?.icon, app.artRevision));
  const logo = $derived(fileUrl(art?.logo));

  $effect(() => onfeature(game?.id ?? null));

  function select(next: number) {
    direction = next < index ? -1 : 1;
    index = (next + featured.length) % featured.length;
    shot = null;
  }

  function onKey(event: KeyboardEvent) {
    if (event.key === "ArrowRight") select(index + 1);
    if (event.key === "ArrowLeft") select(index - 1);
  }
</script>

{#if game}
  <section class="feature" aria-label="Recent games">
    <div class="hero rise">
      {#key hero}
        {#if hero}<img class="picture drift" src={hero} alt="" draggable="false" in:arrive={{ x: 36 * direction }} out:leave />{/if}
      {/key}
      {#if !hero && art?.icon}<img class="picture soft" src={fileUrl(art.icon)} alt="" />{/if}
      {#if art?.genres.length}
        <ul class="genres">
          {#each art.genres.slice(0, 4) as genre (genre)}<li>{genre}</li>{/each}
        </ul>
      {/if}
      <button class="title" onclick={() => openGame(game.id)} aria-label={`Open ${game.name}`}>
        {#key game.id}
          {#if logo && !shot}
            <img class="rise" style:--i={3} src={logo} alt="" draggable="false" />
          {:else if !shot}
            <span class="rise" style:--i={3}>{game.name}</span>
          {/if}
        {/key}
      </button>
      <p class="status">
        <span class="store"><BrandIcon name={game.store} size={15} /></span>
        <span class="pill">{game.playtimeMinutes ? formatPlaytime(game.playtimeMinutes) : storeNames[game.store]}</span>
      </p>
    </div>
    <div class="side">
      <div class="card rise" style:--i={1}>
        {#if backdrop}<img class="wash" src={backdrop} alt="" />{/if}
        {#key game.id}
          <div class="words">
            <h1 class="rise" style:--i={1}>{game.name}</h1>
            <p class="description rise" style:--i={2}>{art?.description ?? `Installed through ${storeNames[game.store]}.`}</p>
          </div>
        {/key}
        <p class="played">{formatLastPlayed(lastPlayed(game))}</p>
        <div class="row">
          <PlayButton {game} />
          <BrandIcon name={game.store} size={18} />
        </div>
      </div>
      {#if art && art.screenshots.length > 1}
        <div class="shots rise" style:--i={2}>
          {#each art.screenshots.slice(0, 2) as path, position (path)}
            <button
              class={{ active: shot === path }}
              aria-label={`Show screenshot ${position + 1}`}
              aria-pressed={shot === path}
              onclick={() => (shot = shot === path ? null : path)}
            >
              <img src={fileUrl(path)} alt="" draggable="false" />
            </button>
          {/each}
        </div>
      {/if}
    </div>
  </section>
  <div class="dots" role="group" aria-label="Choose a game">
    {#each featured as item, position (item.id)}
      <button
        class={{ active: item.id === game.id }}
        aria-label={item.name}
        aria-current={item.id === game.id}
        title={item.name}
        onclick={() => select(position)}
        onkeydown={onKey}
      ></button>
    {/each}
  </div>

  {#if others.length}
    <div class="heading">
      <h2>Your games</h2>
      <button onclick={() => (app.route = { page: "library" })}>See all {games.length}</button>
    </div>
    <div class="shelf">
      {#each others as item, position (item.id)}<Cover game={item} wide={position === 0} index={position + 3} />{/each}
    </div>
  {/if}
{:else if app.loading}
  <div class="feature" role="status" aria-label="Looking for your games">
    <div class="hero skeleton"></div>
    <div class="side"><div class="card skeleton"></div></div>
  </div>
  <div class="shelf waiting">
    {#each [0, 1, 2, 3] as item (item)}<div class="skeleton"></div>{/each}
  </div>
{:else}
  <p class="empty">No installed games found. Install one from any store and rescan, or add one manually.</p>
{/if}

<style>
  .feature { display: grid; grid-template-columns: minmax(0, 1fr) 280px; gap: 14px; height: clamp(320px, 46vh, 460px); }
  .hero { position: relative; overflow: hidden; border-radius: var(--radius); background: var(--surface); }
  .picture { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
  .drift { animation: drift 14s ease-out; }
  @keyframes drift { from { transform: scale(var(--zoomed)); } }
  .picture.soft { filter: blur(60px) saturate(1.5); opacity: 0.6; }
  .hero::after { content: ""; position: absolute; inset: 0; background: linear-gradient(rgb(0 0 0 / 0.28), transparent 26%, transparent 60%, rgb(0 0 0 / 0.5)); pointer-events: none; }
  .genres { position: absolute; z-index: 1; top: 16px; left: 18px; display: flex; gap: 8px; padding: 0; list-style: none; }
  .genres li, .pill { padding: 5px 13px; border-radius: 99px; background: rgb(10 10 12 / 0.62); font-size: 13px; }
  .title { position: absolute; inset: 0; width: 100%; display: grid; place-items: center; padding: 60px 40px 50px; }
  .title img { max-width: min(62%, 480px); max-height: 100%; min-height: 0; object-fit: contain; filter: drop-shadow(0 6px 26px rgb(0 0 0 / 0.55)); }
  .title span { font-size: 46px; font-weight: 600; text-shadow: 0 4px 30px rgb(0 0 0 / 0.7); }
  .status { position: absolute; z-index: 1; left: 18px; bottom: 16px; display: flex; align-items: center; gap: 8px; pointer-events: none; }
  .store { width: 30px; height: 30px; border-radius: 50%; display: grid; place-items: center; background: #fff; color: #111; }
  .side { display: flex; flex-direction: column; gap: 12px; min-height: 0; }
  .card { position: relative; isolation: isolate; overflow: hidden; flex: 1; min-height: 0; display: flex; flex-direction: column; padding: 20px; border-radius: var(--radius); background: var(--surface); }
  .wash { position: absolute; z-index: -1; inset: -30%; width: 160%; height: 160%; object-fit: cover; filter: blur(34px) saturate(1.7) brightness(0.55); }
  h1 { font-size: 22px; line-height: 1.2; }
  .description { flex: none; margin-top: 10px; font-size: 13.5px; line-height: 1.45; color: rgb(255 255 255 / 0.88); overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 5; line-clamp: 5; }
  .played { margin-top: auto; padding-top: 12px; font-size: 13.5px; }
  .row { display: flex; align-items: center; justify-content: space-between; margin-top: 10px; }
  .shots { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; height: 84px; flex: none; }
  .shots button { transition: border-color var(--quick), scale var(--base) var(--ease-spring); }
  .shots button:active { scale: var(--pressed); }
  .shots img { transition: scale var(--slow) var(--ease-out); }
  .shots button:hover img { scale: var(--zoomed); }
  .waiting { margin-top: 74px; }
  .waiting .skeleton { height: 260px; border-radius: var(--radius); }
  .shots button { overflow: hidden; border-radius: 10px; border: 2px solid transparent; }
  .shots .active { border-color: var(--accent); }
  .shots img { width: 100%; height: 100%; object-fit: cover; }
  .dots { display: flex; justify-content: center; margin: 8px 294px 12px 0; }
  .dots button { padding: 9px 5px; }
  .dots button::before { content: ""; display: block; width: 5px; height: 5px; border-radius: 9px; background: rgb(255 255 255 / 0.32); transition: width var(--base) var(--ease-out), background var(--quick); }
  .dots button:hover::before { background: #fff; }
  .dots .active::before, .dots .active:hover::before { width: 28px; background: var(--accent); }
  .heading { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 14px; }
  .heading h2 { font-size: 17px; }
  .heading button { color: var(--soft); }
  .heading button:hover { color: #fff; }
  .shelf { display: grid; grid-template-columns: 2fr repeat(3, minmax(0, 1fr)); gap: 14px; }
  .shelf > :global(:nth-child(n + 5)) { display: none; }
  @media (max-height: 800px) {
    .description { -webkit-line-clamp: 3; line-clamp: 3; }
  }
  @media (min-width: 1500px) {
    .shelf { grid-template-columns: 2fr repeat(5, minmax(0, 1fr)); }
    .shelf > :global(:nth-child(n + 5)) { display: block; }
    .shelf > :global(:nth-child(n + 7)) { display: none; }
  }
</style>
