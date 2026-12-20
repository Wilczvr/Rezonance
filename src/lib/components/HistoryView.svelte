<script lang="ts">
  import Icon from "./Icon.svelte";
  import EmptyState from "./EmptyState.svelte";
  import { asset, fallbackCover } from "../api";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";
  import type { HistoryEntry, MediaItem, MediaType } from "../types";

  const categoryIcons: Record<MediaType, string> = {
    movies: "film",
    series: "tv",
    music: "music",
  };

  function entryLabel(entry: HistoryEntry): string {
    if (entry.mode === "taste") return i18n.t("history.tasteLabel");
    const seed = store.itemById(entry.seedId);
    if (seed) return i18n.t("history.similarLabel", { title: seed.title });
    if (entry.query) return entry.query;
    if (entry.moods.length) {
      return entry.moods.map((m) => i18n.t(`moods.${m}`)).join(", ");
    }
    return i18n.t("history.fallbackLabel");
  }

  function previews(entry: HistoryEntry): MediaItem[] {
    return entry.resultIds
      .slice(0, 3)
      .map((id) => store.itemById(id))
      .filter((x): x is MediaItem => Boolean(x));
  }
</script>

<section class="mb-7">
  <div class="mb-2 text-[0.643rem] font-semibold tracking-[2px] text-[#81798f]">
    {i18n.t("history.eyebrow")}
  </div>
  <h1 class="text-[2rem] font-bold tracking-[-1px] max-[560px]:text-[1.5rem]">
    {i18n.t("history.title")}
  </h1>
  <p class="mt-[10px] text-[0.857rem] leading-[1.9] text-[#9988a8] max-[560px]:text-[0.74rem]">
    {i18n.t("history.subtitle")}
  </p>
</section>

<div class="grid gap-[13px]">
  {#if store.profile?.history.length}
    {#each store.profile.history as entry (entry.id)}
      <article
        class="flex items-center gap-[17px] rounded-[11px] border border-[#30213b] bg-gradient-to-r from-[#1a1122] to-[#111017] p-5 max-[800px]:p-[17px] max-[560px]:flex-wrap max-[560px]:gap-3 max-[560px]:p-[15px]"
      >
        <div
          class="grid h-[42px] w-[42px] shrink-0 place-items-center rounded-[11px] bg-[#30203e] text-[#bb93db] max-[560px]:h-[35px] max-[560px]:w-[35px]"
        >
          <Icon name={categoryIcons[entry.type]} class="h-[19px] w-[19px]" />
        </div>

        <div class="min-w-0 flex-1">
          <h3
            class="overflow-hidden text-ellipsis whitespace-nowrap text-[0.928rem] font-semibold max-[560px]:text-[0.8rem]"
          >
            {entryLabel(entry)}
          </h3>
          <p class="mt-2 text-[0.714rem] leading-[1.8] text-[#957ba5] max-[560px]:text-[0.6rem]">
            {i18n.t("history.itemSummary", {
              category: i18n.t(`categories.${entry.type}`),
              count: entry.resultIds.length,
              date: i18n.formatDate(entry.at),
            })}
          </p>
        </div>

        <div class="flex pr-[13px] max-[1050px]:hidden">
          {#each previews(entry) as preview (preview.id)}
            <img
              src={asset(preview.image)}
              alt={preview.title}
              onerror={fallbackCover}
              class="-mr-[9px] h-[41px] w-[30px] rounded-[5px] border-2 border-[#1c1026] object-cover"
            />
          {/each}
        </div>

        <button
          type="button"
          class="secondary-button whitespace-nowrap max-[560px]:ml-[47px] max-[560px]:px-[11px] max-[560px]:py-2 max-[560px]:text-[0.65rem]"
          onclick={() => store.repeatHistory(entry)}
        >
          {i18n.t("history.repeatAction")}
          <Icon name="arrow" class="h-[14px] w-[14px]" />
        </button>
      </article>
    {/each}
  {:else}
    <EmptyState
      icon="clock"
      title={i18n.t("history.emptyTitle")}
      text={i18n.t("history.emptyBody")}
      actionLabel={i18n.t("history.emptyAction")}
      onaction={() => store.go("discover")}
    />
  {/if}
</div>
