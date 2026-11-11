<script lang="ts">
  import Icon from "./Icon.svelte";
  import StarRating from "./StarRating.svelte";
  import { asset } from "../api";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";
  import type { MediaItem } from "../types";

  let saving = $state(false);

  let ratedEntries = $derived.by(() => {
    const entries = Object.entries(store.profile?.ratings ?? {}).sort((a, b) => b[1] - a[1]);
    return entries
      .map(([id, rating]) => {
        const item = store.itemById(id);
        return item ? { item, rating } : null;
      })
      .filter((x): x is { item: MediaItem; rating: number } => Boolean(x));
  });

  function toggleDraftGenre(genre: string) {
    store.draftGenres = store.draftGenres.includes(genre)
      ? store.draftGenres.filter((x) => x !== genre)
      : [...store.draftGenres, genre];
  }

  function toggleDraftCreator(creator: string) {
    store.draftCreators = store.draftCreators.includes(creator)
      ? store.draftCreators.filter((x) => x !== creator)
      : [...store.draftCreators, creator];
  }

  async function saveTaste() {
    if (saving) return;
    saving = true;
    try {
      await store.saveDraft();
    } finally {
      saving = false;
    }
  }

  async function discoverFromTaste() {
    if (store.hasDraftChanges) {
      await store.saveDraft();
    }
    store.mode = "taste";
    store.seedId = null;
    store.query = "";
    store.moods = [];
    store.filters = {};
    store.go("discover");
    await store.generate(true);
  }
</script>

<section class="mb-7">
  <div class="mb-2 text-[0.643rem] font-semibold tracking-[2px] text-[#81798f]">
    {i18n.t("taste.eyebrow")}
  </div>
  <h1 class="text-[2rem] font-bold tracking-[-1px] max-[560px]:text-[1.5rem]">
    {i18n.t("taste.title")}
  </h1>
  <p class="mt-[10px] text-[0.857rem] leading-[1.9] text-[#9988a8] max-[560px]:text-[0.74rem]">
    {i18n.t("taste.subtitle")}
  </p>
</section>

<div class="mb-[27px] grid grid-cols-3 gap-4 max-[560px]:grid-cols-1 max-[560px]:gap-[10px]">
  <div class="flex min-w-0 items-center gap-[15px] rounded-[12px] border border-[#2f2339] bg-gradient-to-br from-[#211628] to-[#131018] px-[22px] py-[19px] max-[1050px]:gap-[10px] max-[1050px]:p-4 max-[560px]:p-[17px]">
    <Icon name="sliders" class="h-[23px] w-[23px] text-[#a882c6] max-[560px]:h-[25px] max-[560px]:w-[25px]" />
    <div>
      <strong class="text-[1.643rem] tracking-[-1px] max-[1050px]:text-[1.428rem] max-[560px]:text-[1.3rem]">
        {store.profile?.genres.length ?? 0}
      </strong>
      <span class="mt-[3px] block text-[0.714rem] leading-[1.7] text-[#9984ab] max-[560px]:text-[0.65rem]">
        {i18n.t("taste.statGenres")}
      </span>
    </div>
  </div>

  <div class="flex min-w-0 items-center gap-[15px] rounded-[12px] border border-[#2f2339] bg-gradient-to-br from-[#211628] to-[#131018] px-[22px] py-[19px] max-[1050px]:gap-[10px] max-[1050px]:p-4 max-[560px]:p-[17px]">
    <Icon name="star" class="h-[23px] w-[23px] text-[#a882c6] max-[560px]:h-[25px] max-[560px]:w-[25px]" />
    <div>
      <strong class="text-[1.643rem] tracking-[-1px] max-[1050px]:text-[1.428rem] max-[560px]:text-[1.3rem]">
        {ratedEntries.length}
      </strong>
      <span class="mt-[3px] block text-[0.714rem] leading-[1.7] text-[#9984ab] max-[560px]:text-[0.65rem]">
        {i18n.t("taste.statRated")}
      </span>
    </div>
  </div>

  <div class="flex min-w-0 items-center gap-[15px] rounded-[12px] border border-[#2f2339] bg-gradient-to-br from-[#211628] to-[#131018] px-[22px] py-[19px] max-[1050px]:gap-[10px] max-[1050px]:p-4 max-[560px]:p-[17px]">
    <Icon name="bookmark" class="h-[23px] w-[23px] text-[#a882c6] max-[560px]:h-[25px] max-[560px]:w-[25px]" />
    <div>
      <strong class="text-[1.643rem] tracking-[-1px] max-[1050px]:text-[1.428rem] max-[560px]:text-[1.3rem]">
        {store.profile?.saved.length ?? 0}
      </strong>
      <span class="mt-[3px] block text-[0.714rem] leading-[1.7] text-[#9984ab] max-[560px]:text-[0.65rem]">
        {i18n.t("taste.statSaved")}
      </span>
    </div>
  </div>
</div>

<div class="grid grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)] items-start gap-[22px] max-[1200px]:grid-cols-1">
  <div>
    <section class="panel-surface min-w-0 p-[23px] max-[560px]:px-[18px] max-[560px]:py-[22px]">
      <h2 class="mb-[9px] flex items-center gap-[9px] text-[1rem] leading-[1.6] max-[560px]:text-[0.95rem]">
        <Icon name="heart" class="h-[17px] w-[17px] text-[#ac84cc]" />
        {i18n.t("taste.favoriteGenresTitle")}
      </h2>
      <p class="mb-5 text-[0.785rem] leading-[1.9] text-[#95809f] max-[560px]:text-[0.7rem]">
        {i18n.t("taste.favoriteGenresDesc")}
      </p>

      <div class="flex flex-wrap gap-2">
        {#each store.data?.genres ?? [] as genre (genre)}
          {@const active = store.draftGenres.includes(genre)}
          <button
            type="button"
            aria-pressed={active}
            class="flex items-center gap-[6px] rounded-[7px] border px-3 py-2 text-[0.785rem] transition-colors max-[560px]:px-[10px] max-[560px]:text-[0.68rem] {active
              ? 'border-[#9864b9] bg-[#4c2c605c] text-[#d7b4ed]'
              : 'border-[#3e2b4a] bg-[#19101f] text-[#9c86ac] hover:border-[#a67cbd]'}"
            onclick={() => toggleDraftGenre(genre)}
          >
            <Icon name={active ? "check" : "plus"} class="h-3 w-3" />
            {i18n.genre(genre)}
          </button>
        {/each}
      </div>
    </section>

    <section class="panel-surface mt-5 min-w-0 p-[23px] max-[560px]:px-[18px] max-[560px]:py-[22px]">
      <h2 class="mb-[9px] flex items-center gap-[9px] text-[1rem] leading-[1.6] max-[560px]:text-[0.95rem]">
        <Icon name="user" class="h-[17px] w-[17px] text-[#ac84cc]" />
        {i18n.t("taste.creatorsTitle")}
      </h2>
      <p class="mb-5 text-[0.785rem] leading-[1.9] text-[#95809f] max-[560px]:text-[0.7rem]">
        {i18n.t("taste.creatorsDesc")}
      </p>

      {#if store.data?.creators.length}
        <div class="flex flex-wrap gap-[7px]">
          {#each store.data.creators as creator (creator)}
            {@const active = store.draftCreators.includes(creator)}
            <button
              type="button"
              aria-pressed={active}
              class="flex items-center gap-[6px] rounded-[22px] border px-[11px] py-[7px] text-[0.714rem] transition-colors max-[560px]:text-[0.6rem] {active
                ? 'border-[#9160ac] bg-[#3b214b] text-[#d5b1ef]'
                : 'border-[#3b2a45] text-[#9e86ae]'}"
              onclick={() => toggleDraftCreator(creator)}
            >
              <Icon name={active ? "check" : "plus"} class="h-[11px] w-[11px]" />
              {creator}
            </button>
          {/each}
        </div>
      {:else}
        <p class="text-[0.7rem] leading-[1.9] text-[#9e86ae]">
          {i18n.t("taste.creatorsEmpty")}
        </p>
      {/if}

      <div class="mt-[22px] flex flex-wrap items-center justify-between gap-[15px] border-t border-[#32223c] pt-[19px] max-[560px]:gap-2">
        <span class="text-[0.643rem] text-[#8c719e] max-[560px]:text-[0.571rem]">
          {i18n.t(store.hasDraftChanges ? "taste.unsavedChanges" : "taste.savedStatus")}
        </span>
        <button
          type="button"
          disabled={saving}
          class="primary-button max-[560px]:px-[13px] max-[560px]:py-[10px] max-[560px]:text-[0.714rem]"
          onclick={saveTaste}
        >
          <Icon name="check" class="h-4 w-4" />
          {i18n.t("taste.saveButton")}
        </button>
      </div>
    </section>
  </div>

  <aside class="max-[1200px]:grid max-[1200px]:grid-cols-2 max-[1200px]:gap-5 max-[560px]:grid-cols-1">
    <section class="panel-surface min-w-0 p-[23px] max-[1200px]:m-0 max-[560px]:px-[18px] max-[560px]:py-[22px]">
      <h2 class="mb-[9px] flex items-center gap-[9px] text-[1rem] leading-[1.6] max-[560px]:text-[0.95rem]">
        <Icon name="wave" class="h-[17px] w-[17px] text-[#ac84cc]" />
        {i18n.t("taste.profileWheelTitle")}
      </h2>
      <p class="mb-5 text-[0.785rem] leading-[1.9] text-[#95809f] max-[560px]:text-[0.7rem]">
        {i18n.t("taste.profileWheelDesc")}
      </p>

      <div class="taste-wheel">
        <div class="relative z-[1] text-center">
          <strong class="text-[2rem] text-[#d5b7f0]">
            {store.profile?.genres.length ?? 0}
          </strong>
          <small class="mt-[3px] block text-[0.643rem] text-[#8e749e]">
            {i18n.t("taste.yourGenresCount")}
          </small>
        </div>
      </div>

      {#if store.profile?.genres.length}
        {#each store.profile.genres.slice(0, 6) as g (g)}
          <div class="legend-item mt-3 flex items-center justify-between text-[0.714rem] text-[#b59ac9]">
            <span class="mr-auto">{i18n.genre(g)}</span>
            <b class="text-[0.643rem] font-medium text-[#86718f]">{i18n.t("taste.selectedTag")}</b>
          </div>
        {/each}
      {:else}
        <p class="text-[0.785rem] leading-[1.9] text-[#95809f] max-[560px]:text-[0.7rem]">
          {i18n.t("taste.noGenresYet")}
        </p>
      {/if}

      <button
        type="button"
        class="secondary-button mt-[22px] w-full"
        onclick={discoverFromTaste}
      >
        <Icon name="sparkles" class="h-[14px] w-[14px]" />
        {i18n.t("taste.discoverFromTaste")}
      </button>
    </section>

    <section class="panel-surface mt-5 min-w-0 p-[23px] max-[1200px]:m-0 max-[560px]:px-[18px] max-[560px]:py-[22px]">
      <h2 class="mb-[9px] flex items-center gap-[9px] text-[1rem] leading-[1.6] max-[560px]:text-[0.95rem]">
        <Icon name="star" class="h-[17px] w-[17px] text-[#ac84cc]" />
        {i18n.t("taste.yourRatingsTitle")}
      </h2>
      <p class="mb-5 text-[0.785rem] leading-[1.9] text-[#95809f] max-[560px]:text-[0.7rem]">
        {i18n.t("taste.yourRatingsDesc")}
      </p>

      <div class="grid gap-0">
        {#if ratedEntries.length}
          {#each ratedEntries as entry (entry.item.id)}
            <div class="flex items-center gap-3 border-b border-[#2b2034] py-3 last:border-b-0">
              <img
                src={asset(entry.item.image)}
                alt=""
                class="h-[47px] w-[34px] rounded-[4px] object-cover"
              />
              <div class="min-w-0 flex-1">
                <button
                  type="button"
                  class="block max-w-full overflow-hidden text-ellipsis whitespace-nowrap p-0 text-left text-[0.857rem] font-bold hover:text-[#d8b6ff]"
                  onclick={() => store.openDetails(entry.item.id)}
                >
                  {entry.item.title}
                </button>
                <small class="mt-1 block text-[0.643rem] text-[#8f789c]">{entry.item.year}</small>
              </div>
              <div class="ml-auto">
                <StarRating
                  title={entry.item.title}
                  rating={entry.rating}
                  compact
                  onrate={(n) => store.rateItem(entry.item.id, n)}
                />
              </div>
            </div>
          {/each}
        {:else}
          <p class="text-[0.785rem] leading-[1.9] text-[#95809f] max-[560px]:text-[0.7rem]">
            {i18n.t("taste.noRatingsYet")}
          </p>
        {/if}
      </div>
    </section>
  </aside>
</div>
