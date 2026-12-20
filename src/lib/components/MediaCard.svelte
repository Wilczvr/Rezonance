<script lang="ts">
  import Icon from "./Icon.svelte";
  import { asset, fallbackCover } from "../api";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";
  import type { MediaItem, ReasonDetail } from "../types";

  interface Props {
    item: MediaItem & {
      match?: number;
      reasons?: string[];
      reasonDetails?: ReasonDetail[];
    };
    listView?: boolean;
  }

  let { item, listView = false }: Props = $props();
  let saving = $state(false);

  let saved = $derived(store.profile?.saved.includes(item.id) ?? false);
  let rating = $derived(store.profile?.ratings[item.id] ?? 0);
  let reason = $derived.by(() => {
    const formatted = i18n.formatReasons(item);
    if (formatted.length) return formatted[0];
    if (rating) return i18n.t("card.yourRating", { rating });
    return i18n.t("card.savedForMoment");
  });

  async function handleSave(e: MouseEvent) {
    e.stopPropagation();
    if (saving) return;
    saving = true;
    try {
      await store.toggleSaved(item.id);
    } finally {
      saving = false;
    }
  }
</script>

<article
  class="group relative min-w-0 rounded-[10px] transition-transform duration-200 {listView
    ? 'flex items-center gap-[15px] rounded-[10px] border border-[#282030] bg-[#15121c] p-3 hover:-translate-y-1'
    : 'hover:-translate-y-1'}"
>
  <div
    class="relative min-h-0 overflow-hidden rounded-[9px] border border-[#ffffff0b] bg-[#252232] {listView
      ? item.type === 'music'
        ? 'aspect-square w-[85px] shrink-0 max-[560px]:w-[65px]'
        : 'aspect-[2/2.7] w-[76px] shrink-0 max-[560px]:w-[65px]'
      : item.type === 'music'
        ? 'aspect-square'
        : 'aspect-[2/2.85]'}"
  >
    <img
      src={asset(item.image)}
      alt={i18n.t(item.type === "music" ? "card.coverAlt" : "card.posterAlt", {
        title: item.title,
      })}
      loading="lazy"
      onerror={fallbackCover}
      class="block h-full w-full object-cover brightness-[0.91] transition-transform duration-300 group-hover:scale-[1.035] group-hover:brightness-100"
    />

    <button
      type="button"
      class="absolute inset-0 z-[1] w-full cursor-pointer rounded-[8px] bg-gradient-to-t from-[#08091086] via-transparent to-transparent focus-visible:outline-offset-[-4px]"
      aria-label={i18n.t("card.detailsAria", { title: item.title })}
      onclick={() => store.openDetails(item.id)}
    ></button>

    {#if item.match}
      <span
        class="pointer-events-none absolute z-[1] flex max-w-[calc(100%-48px)] items-center gap-1 rounded-[5px] border border-[#7abe9a33] bg-[#0c251fe8] font-bold leading-[1.4] text-[#bcf3d2] {listView
          ? 'top-[5px] left-[5px] px-[5px] py-1 text-[0.5rem]'
          : 'top-[9px] left-[9px] p-[5px] text-[0.51rem] max-[560px]:top-[7px] max-[560px]:left-[6px] max-[560px]:max-w-[calc(100%-46px)] max-[560px]:text-[0.45rem]'}"
        title={i18n.t("card.matchTitle")}
      >
        <Icon name="wave" class="h-[10px] w-[10px]" />
        {i18n.t("card.matchBadge")}
      </span>
    {/if}

    <button
      type="button"
      disabled={saving}
      class="absolute z-[2] grid place-items-center rounded-[6px] border backdrop-blur-[8px] transition-colors {saved
        ? 'border-[#cbb5e958] bg-[#543877bc] text-[#d2b1ff]'
        : 'border-[#d5baff26] bg-[#17131ebf] text-[#d6ccdf]'} hover:bg-[#715292] {listView
        ? 'right-[5px] bottom-[5px] h-6 w-6'
        : 'top-2 right-2 h-[30px] w-[29px] max-[560px]:top-[7px] max-[560px]:right-[6px] max-[560px]:h-[27px] max-[560px]:w-[26px]'}"
      aria-pressed={saved}
      aria-label={i18n.t(
        saved ? "card.removeFromCollection" : "card.saveItem",
        { title: item.title },
      )}
      onclick={handleSave}
    >
      <Icon
        name={saved ? "bookmark" : "plus"}
        class="h-[14px] w-[14px] {saved ? '[&_path]:fill-[#b693e644]' : ''}"
      />
    </button>

    {#if !listView}
      <span
        class="pointer-events-none absolute bottom-3 left-[10px] z-[1] flex items-center gap-[5px] text-[0.57rem] text-[#f1e9f4] opacity-0 transition-opacity duration-200 group-focus-within:opacity-100 group-hover:opacity-100 max-[560px]:bottom-[10px] max-[560px]:text-[0.5rem] max-[560px]:opacity-100"
      >
        <Icon
          name={item.type === "music" ? "headphones" : "play"}
          class="h-3 w-3 [&_path]:fill-current"
        />
        {i18n.t(item.type === "music" ? "card.aboutTrack" : "card.detailsAndTrailer")}
      </span>
    {/if}
  </div>

  <div class={listView ? "min-w-0 p-0" : "px-[1px] pt-3 pb-0 max-[560px]:pt-[10px]"}>
    <button
      type="button"
      class="block max-w-full overflow-hidden text-ellipsis whitespace-nowrap p-0 text-left font-bold leading-[1.7] tracking-[-0.1px] hover:text-[#d8b6ff] {listView
        ? 'text-[0.928rem]'
        : 'text-[0.857rem] min-[1600px]:text-[0.928rem] max-[560px]:text-[0.76rem]'}"
      onclick={() => store.openDetails(item.id)}
    >
      {item.title}
    </button>

    <div
      class="mt-1 flex flex-wrap items-center gap-[6px] leading-[1.7] text-[#8c8199] {listView
        ? 'text-[0.714rem]'
        : 'text-[0.714rem] max-[1250px]:gap-1 max-[560px]:text-[0.62rem]'}"
    >
      {#if item.type === "music"}
        <span>{item.creator}</span>
      {:else}
        <span>{item.year}</span>
        <span class="h-[2px] w-[2px] shrink-0 rounded-full bg-[#63566f]"></span>
        <span>{i18n.genre(item.genres[0] ?? "")}</span>
      {/if}
    </div>

    <div class="mt-[7px] flex flex-wrap gap-[5px]">
      {#each item.genres.slice(0, 2) as genre (genre)}
        <span
          class="rounded-[4px] border border-[#2d2437] px-[5px] py-[2px] text-[0.571rem] text-[#9b8ba8] max-[560px]:text-[0.49rem]"
        >
          {i18n.genre(genre)}
        </span>
      {/each}
    </div>

    <p
      class="card-reason mt-[7px] flex items-start gap-1 leading-[1.8] text-[#877891] {listView
        ? 'text-[0.643rem]'
        : 'text-[0.643rem] max-[560px]:text-[0.57rem] [.compact_&]:hidden'}"
      title={reason}
    >
      <Icon name="sparkles" class="mt-[3px] h-[10px] w-[10px] shrink-0 text-[#9877b7]" />
      <span>{reason}</span>
    </p>
  </div>
</article>
