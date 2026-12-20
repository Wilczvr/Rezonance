<script lang="ts">
  import Icon from "./Icon.svelte";
  import { api, asset, fallbackCover } from "../api";
  import { i18n } from "../i18n/index.svelte";
  import { MOOD_OPTIONS, store } from "../state/app.svelte";
  import type { MediaItem, MediaType, RecommendMode } from "../types";

  const mediaTypes: Array<{ type: MediaType; icon: string }> = [
    { type: "movies", icon: "film" },
    { type: "series", icon: "tv" },
    { type: "music", icon: "music" },
  ];

  const modes: RecommendMode[] = ["mood", "title", "taste"];

  let suggestions = $state<MediaItem[]>([]);
  let suggestionsOpen = $state(false);
  let searchSeq = 0;
  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  let queryInputEl = $state<HTMLInputElement | null>(null);
  let containerEl = $state<HTMLElement | null>(null);

  let seed = $derived(store.itemById(store.seedId));
  let filterCount = $derived(Object.values(store.filters).filter(Boolean).length);
  let availableGenres = $derived(
    [
      ...new Set(
        (store.data?.catalog ?? [])
          .filter((x) => x.type === store.type)
          .flatMap((x) => x.genres),
      ),
    ],
  );

  let durationOptions = $derived(
    store.type === "music"
      ? [
          { value: "", label: i18n.t("discover.anyDuration") },
          { value: "240", label: i18n.t("discover.duration240") },
          { value: "300", label: i18n.t("discover.duration300") },
        ]
      : store.type === "series"
        ? [
            { value: "", label: i18n.t("discover.anyDuration") },
            { value: "50", label: i18n.t("discover.duration50") },
          ]
        : [
            { value: "", label: i18n.t("discover.anyDuration") },
            { value: "120", label: i18n.t("discover.duration120") },
            { value: "150", label: i18n.t("discover.duration150") },
          ],
  );

  function closeSuggestions() {
    suggestionsOpen = false;
    suggestions = [];
  }

  async function runSuggest(q: string) {
    const seq = ++searchSeq;
    if (q.trim().length < 2) {
      closeSuggestions();
      return;
    }
    try {
      const hits = await api.search(q);
      if (seq !== searchSeq || store.query !== q) return;
      if (!hits.length && store.mode !== "title") {
        closeSuggestions();
        return;
      }
      suggestions = hits;
      suggestionsOpen = true;
    } catch (err) {
      if (store.mode === "title") {
        store.toast(i18n.formatError(err), true);
      }
    }
  }

  function handleQueryInput(e: Event) {
    const val = (e.currentTarget as HTMLInputElement).value;
    store.query = val;
    store.seedId = null;
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => runSuggest(val), 220);
  }

  function selectSeed(item: MediaItem) {
    store.seedId = item.id;
    store.query = "";
    store.mode = "title";
    store.error = "";
    searchSeq++;
    closeSuggestions();
  }

  function clearSeed() {
    store.seedId = null;
    store.query = "";
    setTimeout(() => queryInputEl?.focus(), 0);
  }

  async function switchCategory(type: MediaType) {
    if (store.busy) return;
    store.type = type;
    store.filters = {};
    store.limit = 5;
    store.error = "";
    await store.generate();
  }

  function switchMode(mode: RecommendMode) {
    if (store.busy) return;
    store.mode = mode;
    store.error = "";
    store.seedId = null;
    store.query = "";
    closeSuggestions();
    setTimeout(() => queryInputEl?.focus(), 0);
  }

  function toggleMood(mood: string) {
    store.moods = store.moods.includes(mood)
      ? store.moods.filter((m) => m !== mood)
      : [...store.moods, mood];
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    closeSuggestions();
    await store.generate();
  }

  function handleWindowClick(e: MouseEvent) {
    if (containerEl && e.target instanceof Node && !containerEl.contains(e.target)) {
      closeSuggestions();
    }
  }

  function handleQueryKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      closeSuggestions();
      return;
    }
    if (e.key === "ArrowDown" && suggestionsOpen) {
      const first = containerEl?.querySelector<HTMLElement>("[data-suggestion]");
      if (first) {
        e.preventDefault();
        first.focus();
      }
    }
  }

  function handleSuggestionKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      closeSuggestions();
      queryInputEl?.focus();
      return;
    }
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const target = e.currentTarget as HTMLElement;
      const sibling =
        e.key === "ArrowDown" ? target.nextElementSibling : target.previousElementSibling;
      if (sibling instanceof HTMLElement) sibling.focus();
      else queryInputEl?.focus();
    }
  }
</script>

<svelte:window onclick={handleWindowClick} />

<section
  class="generator-surface relative mb-7 px-6 pt-[21px] pb-[18px] min-[1600px]:px-[27px] min-[1600px]:py-6 max-[1250px]:p-5 max-[560px]:mb-[25px] max-[560px]:rounded-[12px] max-[560px]:px-4 max-[560px]:py-5"
  id="generator"
  aria-label={i18n.t("discover.generatorAria")}
>
  <div
    class="mb-5 flex flex-wrap items-center justify-between gap-4 gap-y-[17px] min-[1600px]:mb-[23px] max-[1050px]:gap-3 max-[560px]:mb-[18px] max-[560px]:flex-col max-[560px]:items-stretch max-[560px]:gap-[18px]"
  >
    <div class="flex flex-wrap items-center gap-[9px] max-[560px]:gap-[7px]">
      <Icon name="sparkles" class="h-[17px] w-[17px] text-[#b296df]" />
      <h2 class="text-[1rem] font-bold tracking-[-0.2px] max-[800px]:text-[0.9rem] max-[560px]:text-[0.85rem]">
        {i18n.t("discover.generatorTitle")}
      </h2>
      <span class="ml-[3px] rounded-[4px] border border-[#4c365f] px-[5px] py-[3px] text-[0.5rem] tracking-[0.8px] text-[#b998df] max-[560px]:text-[0.43rem]">
        {i18n.t("discover.forYouBadge")}
      </span>
    </div>

    <div
      class="flex shrink-0 gap-1 rounded-[8px] border border-[#282432] bg-[#0c0c14] p-[3px] max-[560px]:w-full max-[560px]:justify-between max-[560px]:p-1"
      role="group"
      aria-label={i18n.t("discover.mediaTypeAria")}
    >
      {#each mediaTypes as item (item.type)}
        {@const active = store.type === item.type}
        <button
          type="button"
          aria-pressed={active}
          class="flex items-center gap-[7px] rounded-[5px] px-[14px] py-[9px] text-[0.785rem] font-semibold transition-colors max-[1250px]:px-[11px] max-[1250px]:py-[6px] max-[560px]:flex-1 max-[560px]:justify-center max-[560px]:gap-[6px] max-[560px]:px-[6px] max-[560px]:py-[9px] max-[560px]:text-[0.67rem] {active
            ? 'bg-[#352445] text-[#ddc9ff] shadow-[0_1px_3px_#0005]'
            : 'text-[#868094] hover:text-[#e5d3ff]'}"
          onclick={() => switchCategory(item.type)}
        >
          <Icon name={item.icon} class="h-[14px] w-[14px] max-[560px]:h-[15px] max-[560px]:w-[15px]" />
          {i18n.t(`categories.${item.type}`)}
        </button>
      {/each}
    </div>
  </div>

  <div
    class="mb-[13px] flex flex-wrap gap-[23px] max-[1250px]:gap-[18px] max-[1000px]:gap-5 max-[560px]:gap-[15px]"
    role="group"
    aria-label={i18n.t("discover.modeAria")}
  >
    {#each modes as mode (mode)}
      {@const active = store.mode === mode}
      <button
        type="button"
        aria-pressed={active}
        class="relative pt-0 pb-[7px] text-[0.785rem] transition-colors max-[560px]:text-[0.64rem] max-[560px]:leading-[1.6] {active
          ? 'mode-tab-active'
          : 'text-[#807889] hover:text-[#d1b6ef]'}"
        onclick={() => switchMode(mode)}
      >
        {i18n.t(`modes.${mode}`)}
      </button>
    {/each}
  </div>

  <form onsubmit={handleSubmit}>
    <div class="flex items-stretch gap-[10px] max-[800px]:flex-wrap max-[560px]:flex-col max-[560px]:gap-[9px]">
      <div class="relative min-w-0 flex-1 max-[800px]:basis-full" bind:this={containerEl}>
        <div
          class="flex min-h-[58px] items-center gap-3 rounded-[9px] border border-[#35303e] bg-[#0d0d16] px-[14px] transition-all focus-within:border-[#9469c5] focus-within:shadow-[0_0_0_3px_#a789fa0c] max-[560px]:min-h-[46px] max-[560px]:gap-2 max-[560px]:px-[11px]"
        >
          <Icon
            name={store.mode === "taste" ? "user" : "search"}
            class="h-[17px] w-[17px] text-[#766c83]"
          />

          {#if store.mode === "taste"}
            <div class="flex flex-wrap items-center gap-2 py-[13px] text-[0.785rem] leading-[1.8] text-[#b9a7c8]">
              {i18n.t("discover.tasteQuery")}
              <Icon name="sparkles" class="h-[18px] w-[18px] text-[#b991ec]" />
            </div>
          {:else if seed}
            <div class="flex min-w-0 flex-1 flex-wrap items-center gap-2 text-[0.785rem]">
              <img src={asset(seed.image)} alt="" onerror={fallbackCover} class="h-[31px] w-[23px] rounded-[3px] object-cover" />
              <span class="min-w-0 overflow-wrap-anywhere text-[#d3b5ee]">
                {i18n.t("discover.seedPrefix")} <strong>{seed.title}</strong>
              </span>
              <button
                type="button"
                class="icon-button ml-auto h-[25px] w-[25px]"
                aria-label={i18n.t("discover.clearSeedAria")}
                onclick={clearSeed}
              >
                <Icon name="x" class="h-[14px] w-[14px]" />
              </button>
            </div>
          {:else}
            <input
              bind:this={queryInputEl}
              id="query"
              type="text"
              maxlength="500"
              value={store.query}
              autocomplete="off"
              role="combobox"
              aria-autocomplete="list"
              aria-controls="suggestions"
              aria-expanded={suggestionsOpen}
              aria-label={i18n.t(
                store.mode === "title" ? "discover.queryLabelTitle" : "discover.queryLabelMood",
              )}
              placeholder={i18n.t(
                store.mode === "title"
                  ? "discover.queryPlaceholderTitle"
                  : "discover.queryPlaceholderMood",
              )}
              class="min-w-0 flex-1 border-0 bg-transparent py-[14px] text-[0.857rem] text-[#e8e0ef] shadow-none placeholder:text-[#736d7e] focus:border-0 focus:shadow-none max-[560px]:py-[15px] max-[560px]:text-[0.72rem]"
              oninput={handleQueryInput}
              onkeydown={handleQueryKeydown}
            />
            <span
              class="rounded-[4px] border border-[#38303f] px-1 py-[1px] text-[0.571rem] text-[#63596d] max-[560px]:hidden"
              aria-hidden="true"
            >
              ↵
            </span>
          {/if}
        </div>

        {#if suggestionsOpen}
          <div
            id="suggestions"
            role="listbox"
            class="absolute top-[calc(100%+6px)] right-0 left-0 z-20 max-h-[320px] overflow-auto rounded-[10px] border border-[#4d3b60] bg-[#1a1525] p-[6px] shadow-[0_20px_45px_#0009]"
          >
            {#if suggestions.length}
              {#each suggestions as item (item.id)}
                <button
                  type="button"
                  role="option"
                  aria-selected="false"
                  data-suggestion
                  class="flex w-full items-center gap-[11px] rounded-[6px] p-[9px] text-left leading-[1.6] hover:bg-[#342343] focus:bg-[#342343]"
                  onclick={() => selectSeed(item)}
                  onkeydown={handleSuggestionKeydown}
                >
                  <img
                    src={asset(item.image)}
                    alt=""
                    onerror={fallbackCover}
                    class="h-10 w-[29px] rounded-[4px] object-cover"
                  />
                  <span>
                    <strong class="block text-[0.785rem] leading-[1.7]">{item.title}</strong>
                    <small class="mt-1 block text-[0.643rem] text-[#a097ac]">
                      {i18n.t(`categories.${item.type}`)} · {item.year} · {item.creator}
                    </small>
                  </span>
                  <Icon name="arrow" class="ml-auto h-[13px] w-[13px] text-[#9b7cbb]" />
                </button>
              {/each}
            {:else}
              <p class="p-[15px] text-[0.785rem] leading-[1.8] text-[#b5a7c1]">
                {i18n.t("discover.suggestionsEmpty")}
              </p>
            {/if}
          </div>
        {/if}
      </div>

      <button
        type="submit"
        disabled={store.busy}
        class="primary-button min-w-[200px] whitespace-normal leading-[1.5] max-[1250px]:min-w-[145px] max-[1250px]:px-[14px] max-[800px]:flex-1 max-[560px]:min-h-[48px] max-[560px]:w-full max-[560px]:text-[0.75rem]"
      >
        <Icon
          name={store.busy ? "refresh" : "sparkles"}
          class="h-4 w-4 {store.busy ? 'animate-spin-slow' : ''}"
        />
        {i18n.t(store.busy ? "discover.searchButtonBusy" : "discover.searchButton")}
      </button>
    </div>

    <div
      class="mt-[13px] flex flex-wrap items-center justify-between gap-3 max-[1050px]:items-start max-[800px]:items-center max-[560px]:mt-[14px] max-[560px]:items-start max-[560px]:gap-2"
    >
      <div class="flex flex-wrap items-center gap-2 max-[1050px]:gap-[5px] max-[560px]:gap-[6px]">
        {#if store.mode === "mood"}
          <span class="mr-[1px] text-[0.643rem] text-[#6e667b] max-[1250px]:hidden">
            {i18n.t("discover.moodPrompt")}
          </span>
          {#each MOOD_OPTIONS as mood (mood.key)}
            {@const active = store.moods.includes(mood.key)}
            <button
              type="button"
              aria-pressed={active}
              class="flex items-center gap-[5px] rounded-[20px] border px-[11px] py-[7px] text-[0.714rem] transition-colors max-[1250px]:px-[7px] max-[1250px]:py-[5px] max-[1250px]:text-[0.571rem] max-[560px]:px-[9px] max-[560px]:py-[7px] max-[560px]:text-[0.57rem] {active
                ? 'border-[#8a58b4] bg-[#3d245666] text-[#dab9fc]'
                : 'border-[#2d2739] bg-[#191520] text-[#aaa0b9] hover:border-[#78608e] hover:text-[#e5cffe]'}"
              onclick={() => toggleMood(mood.key)}
            >
              <Icon name={mood.icon} class="h-[11px] w-[11px] text-[#9480a5]" />
              {i18n.t(`moods.${mood.key}`)}
            </button>
          {/each}
        {:else if store.mode === "title"}
          <span class="mt-[11px] flex items-center gap-[5px] text-[0.714rem] text-[#71667e] max-[560px]:text-[0.5rem]">
            <Icon name="info" class="h-[11px] w-[11px]" />
            {i18n.t("discover.titleNote")}
          </span>
        {:else}
          <span class="mt-[11px] flex flex-wrap items-center gap-[5px] text-[0.714rem] text-[#71667e] max-[560px]:text-[0.5rem]">
            <Icon name="check" class="h-[11px] w-[11px]" />
            {i18n.t("discover.tasteNote", {
              genres: store.profile?.genres.length ?? 0,
              ratings: Object.keys(store.profile?.ratings ?? {}).length,
            })}
            <button
              type="button"
              class="py-1 text-[0.785rem] text-[#bca1e1] hover:text-[#eddaff]"
              onclick={() => store.go("taste")}
            >
              {i18n.t("discover.editTaste")}
            </button>
          </span>
        {/if}
      </div>

      <button
        type="button"
        aria-expanded={store.filterOpen}
        class="flex items-center gap-[6px] py-[5px] text-[0.714rem] whitespace-nowrap text-[#91849f] max-[560px]:mt-[2px] max-[560px]:gap-1 max-[560px]:text-[0.62rem]"
        onclick={() => (store.filterOpen = !store.filterOpen)}
      >
        <Icon name="sliders" class="h-[13px] w-[13px] max-[560px]:w-[11px]" />
        {i18n.t("discover.filtersButton")}
        {#if filterCount > 0}
          <span class="grid h-[14px] w-[14px] place-items-center rounded-full bg-[#755094] text-[0.571rem] text-white">
            {filterCount}
          </span>
        {/if}
        <Icon name="down" class="h-[13px] w-[13px]" />
      </button>
    </div>

    {#if store.filterOpen}
      <div class="mt-4 flex flex-wrap items-end gap-3 border-t border-[#2a2434] pt-4">
        <div class="grid min-w-[140px] flex-1 gap-[7px] max-[560px]:flex-[1_0_40%]">
          <label for="genre-filter" class="text-[0.714rem] text-[#9c90ad]">
            {i18n.t("discover.filtersGenre")}
          </label>
          <select
            id="genre-filter"
            value={store.filters.genre ?? ""}
            onchange={(e) => {
              store.filters = {
                ...store.filters,
                genre: (e.currentTarget as HTMLSelectElement).value,
              };
            }}
            class="w-full rounded-[7px] px-[10px] py-[9px] text-[0.785rem] max-[560px]:text-[0.714rem]"
          >
            <option value="">{i18n.t("discover.anyGenre")}</option>
            {#each availableGenres as genre (genre)}
              <option value={genre}>{i18n.genre(genre)}</option>
            {/each}
          </select>
        </div>

        <div class="grid min-w-[140px] flex-1 gap-[7px] max-[560px]:flex-[1_0_40%]">
          <label for="year-filter" class="text-[0.714rem] text-[#9c90ad]">
            {i18n.t("discover.filtersYear")}
          </label>
          <select
            id="year-filter"
            value={store.filters.year ?? ""}
            onchange={(e) => {
              store.filters = {
                ...store.filters,
                year: (e.currentTarget as HTMLSelectElement).value,
              };
            }}
            class="w-full rounded-[7px] px-[10px] py-[9px] text-[0.785rem] max-[560px]:text-[0.714rem]"
          >
            <option value="">{i18n.t("discover.anyYear")}</option>
            <option value="2020">{i18n.t("discover.year2020")}</option>
            <option value="2010">{i18n.t("discover.year2010")}</option>
            <option value="2000">{i18n.t("discover.year2000")}</option>
          </select>
        </div>

        <div class="grid min-w-[140px] flex-1 gap-[7px] max-[560px]:flex-[1_0_40%]">
          <label for="duration-filter" class="text-[0.714rem] text-[#9c90ad]">
            {i18n.t(
              store.type === "music"
                ? "discover.filtersDurationMusic"
                : store.type === "series"
                  ? "discover.filtersDurationSeries"
                  : "discover.filtersDurationMovies",
            )}
          </label>
          <select
            id="duration-filter"
            value={store.filters.maxDuration ?? ""}
            onchange={(e) => {
              store.filters = {
                ...store.filters,
                maxDuration: (e.currentTarget as HTMLSelectElement).value,
              };
            }}
            class="w-full rounded-[7px] px-[10px] py-[9px] text-[0.785rem] max-[560px]:text-[0.714rem]"
          >
            {#each durationOptions as opt (opt.value)}
              <option value={opt.value}>{opt.label}</option>
            {/each}
          </select>
        </div>

        <button
          type="button"
          class="py-[10px] text-[0.714rem] text-[#bca1e1] hover:text-[#eddaff] max-[560px]:text-[0.643rem]"
          onclick={() => (store.filters = {})}
        >
          {i18n.t("discover.clearFilters")}
        </button>
      </div>
    {/if}

    {#if store.error}
      <p class="mt-[11px] flex items-center gap-2 text-[0.714rem] text-[#f6b4c0]" role="alert">
        <Icon name="info" class="h-[14px] w-[14px]" />
        {store.error}
      </p>
    {/if}
  </form>
</section>
