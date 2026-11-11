<script lang="ts">
  import MediaCard from "./MediaCard.svelte";
  import EmptyState from "./EmptyState.svelte";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";
  import type { MediaItem, MediaType } from "../types";

  const tabs: Array<"all" | MediaType> = ["all", "movies", "series", "music"];

  let savedItems = $derived(
    (store.profile?.saved ?? [])
      .map((id) => store.itemById(id))
      .filter((x): x is MediaItem => Boolean(x)),
  );

  let filteredItems = $derived.by(() => {
    const bcp47 = i18n.locale === "pl" ? "pl" : "en";
    const q = store.collectionQuery.toLocaleLowerCase(bcp47);
    return savedItems.filter(
      (item) =>
        (store.collectionType === "all" || item.type === store.collectionType) &&
        (!q || `${item.title} ${item.creator}`.toLocaleLowerCase(bcp47).includes(q)),
    );
  });

  function countFor(tab: "all" | MediaType): number {
    return tab === "all"
      ? savedItems.length
      : savedItems.filter((x) => x.type === tab).length;
  }
</script>

<section class="mb-7">
  <div class="mb-2 text-[0.643rem] font-semibold tracking-[2px] text-[#81798f]">
    {i18n.t("collection.eyebrow")}
  </div>
  <h1 class="text-[2rem] font-bold tracking-[-1px] max-[560px]:text-[1.5rem]">
    {i18n.t("collection.title")}
  </h1>
  <p class="mt-[10px] text-[0.857rem] leading-[1.9] text-[#9988a8] max-[560px]:text-[0.74rem]">
    {i18n.t("collection.subtitle")}
  </p>
</section>

<div class="mb-[23px] flex flex-wrap items-center justify-between gap-3">
  <div class="flex flex-wrap gap-[5px]" role="group" aria-label={i18n.t("collection.tabsAria")}>
    {#each tabs as tab (tab)}
      {@const active = store.collectionType === tab}
      <button
        type="button"
        aria-pressed={active}
        class="rounded-[7px] border px-3 py-2 text-[0.714rem] transition-colors max-[560px]:px-[10px] max-[560px]:text-[0.65rem] {active
          ? 'border-[#77508d] bg-[#34213f] text-[#ddc4fa]'
          : 'border-[#2e2339] text-[#a894b5]'}"
        onclick={() => (store.collectionType = tab)}
      >
        {i18n.t(`categories.${tab}`)}
        <span class="ml-[5px] text-[0.571rem] text-[#9b80b1]">{countFor(tab)}</span>
      </button>
    {/each}
  </div>

  <input
    type="text"
    aria-label={i18n.t("collection.searchAria")}
    placeholder={i18n.t("collection.searchPlaceholder")}
    bind:value={store.collectionQuery}
    class="w-[180px] rounded-[7px] px-3 py-[9px] text-[0.714rem] max-[560px]:w-full max-[560px]:text-[0.7rem]"
  />
</div>

<div
  class="grid grid-cols-[repeat(auto-fill,minmax(175px,1fr))] gap-[18px] max-[800px]:grid-cols-[repeat(auto-fill,minmax(160px,1fr))] max-[560px]:grid-cols-2 max-[560px]:gap-x-[13px] max-[560px]:gap-y-[22px] [.compact_&]:grid-cols-[repeat(auto-fill,minmax(150px,1fr))] [.compact_&]:gap-[14px] max-[560px]:[.compact_&]:grid-cols-2"
>
  {#if filteredItems.length}
    {#each filteredItems as item (item.id)}
      <MediaCard {item} />
    {/each}
  {:else}
    <EmptyState
      icon={store.collectionQuery ? "search" : "bookmark"}
      title={i18n.t(
        store.collectionQuery ? "collection.liveEmptyTitle" : "collection.emptyTitle",
      )}
      text={i18n.t(
        store.collectionQuery
          ? "collection.liveEmptyBody"
          : "collection.emptyBodyEmpty",
      )}
      actionLabel={store.collectionQuery ? undefined : i18n.t("collection.emptyAction")}
      onaction={store.collectionQuery ? undefined : () => store.go("discover")}
    />
  {/if}
</div>
