<script lang="ts">
  import Icon from "./Icon.svelte";
  import Generator from "./Generator.svelte";
  import MediaCard from "./MediaCard.svelte";
  import EmptyState from "./EmptyState.svelte";
  import { asset } from "../api";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";

  let sortedResults = $derived.by(() => {
    const bcp47 = i18n.locale === "pl" ? "pl" : "en";
    return [...store.results].sort((a, b) =>
      store.sort === "year"
        ? b.year - a.year
        : store.sort === "title"
          ? a.title.localeCompare(b.title, bcp47)
          : b.match - a.match,
    );
  });

  let headingTitle = $derived.by(() => {
    if (store.resultLabel === "initial" || store.resultLabel === "taste") {
      return i18n.t("discover.resultsTitleInitial");
    }
    if (store.resultLabel === "title") {
      const seed = store.itemById(store.seedId);
      return seed
        ? i18n.t("discover.resultsTitleSeed", { title: seed.title })
        : i18n.t("discover.resultsTitleSeedFallback");
    }
    return i18n.t("discover.resultsTitleMood");
  });

  let headingSubtitle = $derived(
    store.resultLabel === "taste" || store.resultLabel === "initial"
      ? i18n.t("discover.resultsSubtitleTaste")
      : i18n.t("discover.resultsSubtitleCount", {
          count: sortedResults.length,
          category: i18n.t(`categories.${store.type}`),
        }),
  );

  async function resetResults() {
    store.filters = {};
    store.moods = [];
    store.query = "";
    store.seedId = null;
    store.mode = "taste";
    await store.generate();
  }

  function focusQuery() {
    document
      .querySelector("#generator")
      ?.scrollIntoView({ behavior: "smooth", block: "center" });
    if (store.mode === "taste") {
      store.mode = "mood";
    }
    setTimeout(() => {
      document.querySelector<HTMLInputElement>("#query")?.focus();
    }, 30);
  }
</script>

<section class="mb-[23px] flex items-center justify-between max-[800px]:mb-5">
  <div>
    <div class="mb-2 text-[0.643rem] font-semibold tracking-[2px] text-[#81798f] max-[560px]:text-[0.5rem] max-[560px]:tracking-[1.6px]">
      {i18n.t("discover.eyebrow")}
    </div>
    <h1 class="text-[1.857rem] font-bold leading-[1.45] tracking-[-1px] min-[1600px]:text-[2.143rem] max-[800px]:text-[1.714rem] max-[560px]:text-[1.4rem] max-[560px]:leading-[1.4]">
      {i18n.t("discover.headline")}
    </h1>
    <p class="mt-[7px] text-[0.857rem] text-[var(--color-muted)] max-[560px]:max-w-[310px] max-[560px]:text-[0.7rem] max-[560px]:leading-[1.9]">
      {i18n.t("discover.subtitle")}
    </p>
  </div>
  <div class="flex items-center gap-2 text-[0.714rem] text-[#9790a5] max-[1250px]:hidden">
    <Icon name="sparkles" class="h-[15px] w-[15px] text-[#b79cd9]" />
    {i18n.t("discover.todayPill")}
  </div>
</section>

<section
  class="welcome-hero relative mb-[25px] min-h-[280px] overflow-hidden rounded-[15px] border border-[#3e3446] bg-[#1c1720] max-[560px]:mb-5 max-[560px]:rounded-[12px]"
  aria-label={i18n.t("discover.heroAria")}
>
  <img
    class="absolute inset-0 left-auto right-0 h-full w-[60%] object-contain object-center opacity-70 max-[800px]:w-[65%]"
    src={asset("logo.png")}
    alt=""
  />
  <div
    class="relative z-[1] min-h-[280px] max-w-[650px] p-[30px] max-[1200px]:max-w-full max-[800px]:p-[23px] max-[560px]:px-5 max-[560px]:py-[23px]"
  >
    <div class="mb-[11px] flex items-center gap-[7px] text-[0.571rem] font-bold tracking-[1.8px] text-[#d4bbf4] max-[560px]:text-[0.5rem]">
      <Icon name="wave" class="h-[14px] w-[14px]" />
      {i18n.t("discover.heroLabel")}
    </div>
    <h2 class="mb-[10px] text-[1.9rem] font-bold leading-[1.25] tracking-[-1.4px] max-[800px]:text-[1.7rem] max-[560px]:max-w-[260px] max-[560px]:text-[1.6rem]">
      {i18n.t("discover.heroTitleLine1")}<br />
      <span class="text-[#c4a9f3]">{i18n.t("discover.heroTitleLine2")}</span>
    </h2>
    <p class="max-w-[460px] text-[0.785rem] leading-[1.9] text-[#b8b0bd] max-[800px]:max-w-[70%] max-[560px]:max-w-[75%] max-[560px]:text-[0.67rem]">
      {i18n.t("discover.heroDescription")}
    </p>
    <button
      type="button"
      class="subtle-button mt-4 text-[0.785rem] max-[560px]:mt-[13px] max-[560px]:text-[0.65rem] max-[560px]:leading-[1.8]"
      onclick={() => store.go("taste")}
    >
      {i18n.t("discover.heroAction")}
      <Icon name="arrow" class="h-[15px] w-[15px]" />
    </button>
  </div>
</section>

<Generator />

<section id="results" aria-label={i18n.t("discover.resultsAria")} aria-live="polite">
  {#if !store.data?.catalog.length}
    <EmptyState
      icon="film"
      title={i18n.t("discover.emptyLibraryTitle")}
      text={i18n.t("discover.emptyLibraryBody")}
      actionLabel={i18n.t("discover.emptyLibraryAction")}
      onaction={() => store.go("taste")}
    />
  {:else}
    <div class="mb-[18px] flex flex-wrap items-center justify-between gap-[15px] gap-y-[13px] max-[560px]:mb-4 max-[560px]:items-start max-[560px]:gap-[10px]">
      <div>
        <h2 class="text-[1.286rem] font-bold tracking-[-0.5px] max-[800px]:text-[1.214rem] max-[560px]:text-[1.15rem] max-[560px]:leading-[1.4]">
          {headingTitle}
        </h2>
        <p class="mt-[6px] flex items-center gap-[5px] text-[0.785rem] text-[#847b91] max-[560px]:block max-[560px]:max-w-[240px] max-[560px]:text-[0.6rem] max-[560px]:leading-[1.8]">
          <Icon name="sparkles" class="h-3 w-3 text-[#b399ce] max-[560px]:mr-[3px] max-[560px]:w-[10px]" />
          {headingSubtitle}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-[11px] max-[560px]:gap-[5px]">
        <select
          id="sort"
          aria-label={i18n.t("discover.sortAria")}
          value={store.sort}
          onchange={(e) => {
            store.sort = (e.currentTarget as HTMLSelectElement).value as "match" | "year" | "title";
          }}
          class="max-w-[230px] border-0 bg-transparent px-[3px] py-[6px] text-[0.714rem] text-[#91859f] shadow-none max-[560px]:w-auto max-[560px]:max-w-[220px] max-[560px]:px-0 max-[560px]:text-[0.6rem]"
        >
          <option value="match">{i18n.t("discover.sortMatch")}</option>
          <option value="year">{i18n.t("discover.sortYear")}</option>
          <option value="title">{i18n.t("discover.sortTitle")}</option>
        </select>

        <div
          class="flex gap-[2px] rounded-[6px] border border-[#2b2535] p-[2px] max-[560px]:hidden"
          role="group"
          aria-label={i18n.t("discover.viewAria")}
        >
          <button
            type="button"
            aria-pressed={store.view === "grid"}
            aria-label={i18n.t("discover.viewGrid")}
            class="grid h-[26px] w-[27px] place-items-center rounded-[4px] {store.view === 'grid'
              ? 'bg-[#302438] text-[#c3a8df]'
              : 'text-[#6e637b]'}"
            onclick={() => (store.view = "grid")}
          >
            <Icon name="grid" class="h-[13px] w-[13px]" />
          </button>
          <button
            type="button"
            aria-pressed={store.view === "list"}
            aria-label={i18n.t("discover.viewList")}
            class="grid h-[26px] w-[27px] place-items-center rounded-[4px] {store.view === 'list'
              ? 'bg-[#302438] text-[#c3a8df]'
              : 'text-[#6e637b]'}"
            onclick={() => (store.view = "list")}
          >
            <Icon name="list" class="h-[13px] w-[13px]" />
          </button>
        </div>
      </div>
    </div>

    {#if store.busy}
      <div
        class="grid grid-cols-5 gap-[18px] max-[560px]:grid-cols-2 max-[560px]:gap-[15px]"
        aria-label={i18n.t("discover.searchingAria")}
      >
        {#each [1, 2, 3, 4, 5] as idx (idx)}
          <div class="skeleton-card"></div>
        {/each}
      </div>
    {:else}
      <div
        class={store.view === "list"
          ? "grid grid-cols-2 gap-3 max-[1000px]:grid-cols-1"
          : "grid grid-cols-[repeat(auto-fill,minmax(175px,1fr))] gap-[18px] min-[1600px]:gap-[22px] max-[1250px]:gap-[13px] max-[800px]:grid-cols-[repeat(auto-fill,minmax(160px,1fr))] max-[560px]:grid-cols-2 max-[560px]:gap-x-[13px] max-[560px]:gap-y-[22px] [.compact_&]:grid-cols-[repeat(auto-fill,minmax(150px,1fr))] [.compact_&]:gap-[14px] max-[560px]:[.compact_&]:grid-cols-2"}
      >
        {#if sortedResults.length}
          {#each sortedResults.slice(0, store.limit) as item (item.id)}
            <MediaCard {item} listView={store.view === "list"} />
          {/each}
        {:else}
          <EmptyState
            icon="search"
            title={i18n.t("discover.emptyResultsTitle")}
            text={i18n.t("discover.emptyResultsBody")}
            actionLabel={i18n.t("discover.emptyResultsAction")}
            onaction={resetResults}
          />
        {/if}
      </div>

      {#if sortedResults.length > store.limit}
        <div class="mt-[23px] flex items-center justify-center">
          <button
            type="button"
            class="secondary-button px-4 py-[9px]"
            onclick={() => (store.limit += store.type === "music" ? 8 : 5)}
          >
            {i18n.t("discover.showMore")}
            <Icon name="down" class="h-[14px] w-[14px]" />
          </button>
        </div>
      {:else if sortedResults.length > 0}
        <div class="mt-[23px] flex items-center justify-center">
          <button type="button" class="subtle-button" onclick={focusQuery}>
            {i18n.t("discover.tryAnotherVibe")}
            <Icon name="arrow" class="h-[15px] w-[15px]" />
          </button>
        </div>
      {/if}
    {/if}
  {/if}
</section>

<section
  class="mt-7 flex flex-wrap items-center gap-3 rounded-[11px] border border-[#282230] bg-gradient-to-r from-[#1c1524] to-[#111018] px-5 py-4 max-[560px]:mt-[25px] max-[560px]:items-start max-[560px]:gap-[10px] max-[560px]:px-[14px] max-[560px]:py-4"
>
  <div class="grid h-[33px] w-[33px] shrink-0 place-items-center rounded-[9px] bg-[#36213f85] text-[#b68cd6] max-[560px]:h-[30px] max-[560px]:w-[30px]">
    <Icon name="sliders" class="h-[18px] w-[18px]" />
  </div>
  <div class="max-[560px]:flex-1">
    <h3 class="text-[0.857rem] font-semibold max-[560px]:text-[0.77rem]">
      {i18n.t("discover.insightTitle")}
    </h3>
    <p class="mt-1 text-[0.714rem] leading-[1.8] text-[#8d7f99] max-[560px]:text-[0.65rem]">
      {i18n.t("discover.insightBody")}
    </p>
  </div>
  <button
    type="button"
    class="subtle-button ml-auto whitespace-nowrap text-[0.714rem] max-[560px]:ml-[43px] max-[560px]:text-[0.65rem]"
    onclick={() => store.go("taste")}
  >
    {i18n.t("discover.insightAction")}
    <Icon name="arrow" class="h-[15px] w-[15px]" />
  </button>
</section>
