<script lang="ts">
  import Icon from "./Icon.svelte";
  import StarRating from "./StarRating.svelte";
  import { asset, fallbackCover } from "../api";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";
  import type { MediaItem, ReasonDetail } from "../types";

  interface Props {
    id: string;
  }

  let { id }: Props = $props();
  let trailerUnavailable = $state(false);
  let dialogEl = $state<HTMLDialogElement | null>(null);

  let item = $derived.by((): (MediaItem & { match?: number; reasons?: string[]; reasonDetails?: ReasonDetail[] }) | undefined => {
    return store.results.find((r) => r.id === id) ?? store.itemById(id);
  });

  let rating = $derived(store.profile?.ratings[id] ?? 0);
  let saved = $derived(store.profile?.saved.includes(id) ?? false);
  let seen = $derived(store.profile?.seen.includes(id) ?? false);
  let reasons = $derived.by(() => {
    if (!item) return [];
    const formatted = i18n.formatReasons(item);
    if (formatted.length) return formatted;
    return [
      i18n.t("reasons.fallbackSummary", {
        genres: item.genres.slice(0, 2).map((g) => i18n.genre(g)).join(", "),
        tags: item.tags.slice(0, 2).join(", "),
      }),
    ];
  });

  $effect(() => {
    id;
    trailerUnavailable = false;
  });

  $effect(() => {
    if (dialogEl && !dialogEl.open) {
      dialogEl.showModal();
    }
  });

  function handleBackdropClick(e: MouseEvent) {
    if (!dialogEl || e.target !== dialogEl) return;
    const rect = dialogEl.getBoundingClientRect();
    if (
      e.clientX < rect.left ||
      e.clientX > rect.right ||
      e.clientY < rect.top ||
      e.clientY > rect.bottom
    ) {
      store.closeModal();
    }
  }

  async function findSimilar() {
    if (!item) return;
    store.type = item.type;
    store.mode = "title";
    store.seedId = item.id;
    store.query = "";
    store.filters = {};
    store.moods = [];
    store.closeModal();
    if (store.route !== "discover") {
      store.go("discover");
    }
    await store.generate(true);
  }
</script>

{#if item}
  <dialog
    bind:this={dialogEl}
    class="rezonance-dialog"
    aria-labelledby="modal-title"
    onclick={handleBackdropClick}
    oncancel={(e) => {
      e.preventDefault();
      store.closeModal();
    }}
  >
    <button
      type="button"
      class="icon-button sticky top-[14px] right-auto left-auto z-[5] mt-[14px] mr-[14px] -mb-[46px] ml-auto flex h-8 w-8 shrink-0 rounded-full border-[#7c5d8650] bg-[#17101ec9] text-[#e1cced]"
      aria-label={i18n.t("modal.closeAria")}
      onclick={() => store.closeModal()}
    >
      <Icon name="x" class="h-[17px] w-[17px]" />
    </button>

    <div
      class="relative grid grid-cols-[192px_1fr] gap-[27px] bg-[radial-gradient(at_0_0,#7c569a2c,transparent_70%)] px-[34px] pt-[33px] pb-[27px] max-[560px]:grid-cols-[90px_minmax(0,1fr)] max-[560px]:gap-[14px] max-[560px]:px-[17px] max-[560px]:pt-[25px] max-[560px]:pb-5"
    >
      <img
        src={asset(item.image)}
        alt={item.title}
        onerror={fallbackCover}
        class="w-[192px] rounded-[10px] object-cover shadow-[0_10px_30px_#0006] max-[560px]:w-[90px] max-[560px]:rounded-[7px] {item.type ===
        'music'
          ? 'aspect-square'
          : 'aspect-[2/3]'}"
      />

      <div class="min-w-0 pt-3 pr-4 max-[560px]:p-0">
        <div class="mb-[10px] text-[0.571rem] tracking-[1.8px] text-[#a88fb9] max-[560px]:mb-2 max-[560px]:text-[0.43rem] max-[560px]:tracking-[1px]">
          {i18n.t(`categories.${item.type}`)} · REZONANCE
        </div>
        <h2
          id="modal-title"
          class="mb-[6px] text-[2.071rem] leading-[1.3] tracking-[-1px] max-[560px]:pr-[14px] max-[560px]:text-[1.2rem] max-[560px]:tracking-[-0.6px]"
        >
          {item.title}
        </h2>
        {#if item.original}
          <p class="mb-[14px] text-[0.785rem] text-[#987eab] max-[560px]:mb-[10px] max-[560px]:text-[0.643rem]">
            {item.original}
          </p>
        {/if}

        <div class="mt-[13px] flex flex-wrap items-center gap-[9px] text-[0.714rem] text-[#ab8fbd] max-[560px]:mt-[9px] max-[560px]:gap-[5px] max-[560px]:text-[0.6rem]">
          <span>{item.year}</span>
          <span class="h-[2px] w-[2px] shrink-0 rounded-full bg-[#63566f]"></span>
          <Icon name="clock" class="h-3 w-3" />
          <span>{i18n.formatDuration(item)}</span>
        </div>

        <div class="mt-[13px] flex flex-wrap items-center gap-[9px] text-[0.714rem] text-[#ab8fbd] max-[560px]:mt-[9px] max-[560px]:gap-[5px] max-[560px]:text-[0.6rem]">
          <Icon name="user" class="h-3 w-3" />
          {item.creator}
        </div>

        <div class="mt-[14px] flex flex-wrap gap-[6px] max-[560px]:mt-[9px] max-[560px]:gap-1">
          {#each item.genres as genre (genre)}
            <span class="rounded-[5px] border border-[#4d345a] px-[7px] py-1 text-[0.571rem] text-[#b99aca] max-[560px]:px-[5px] max-[560px]:py-[3px] max-[560px]:text-[0.5rem]">
              {i18n.genre(genre)}
            </span>
          {/each}
        </div>

        <p class="mt-[17px] text-[0.785rem] leading-[1.9] text-[#b9a6c4] max-[560px]:col-span-full max-[560px]:text-[0.68rem]">
          {item.description}
        </p>

        <div class="mt-[21px] flex flex-wrap gap-[10px] max-[560px]:mt-[15px] max-[560px]:gap-[7px]">
          <button
            type="button"
            class="primary-button px-3 py-[9px] text-[0.714rem] whitespace-normal leading-[1.5] max-[560px]:p-[10px] max-[560px]:text-[0.62rem]"
            onclick={() => store.toggleSaved(item.id)}
          >
            <Icon name={saved ? "check" : "plus"} class="h-4 w-4 max-[560px]:w-[15px]" />
            {i18n.t(saved ? "modal.inCollection" : "modal.saveForLater")}
          </button>

          <button
            type="button"
            class="secondary-button px-3 py-[9px] text-[0.714rem] whitespace-normal leading-[1.5] max-[560px]:p-[10px] max-[560px]:text-[0.62rem] {seen
              ? 'is-active'
              : ''}"
            onclick={() => store.toggleSeen(item.id)}
          >
            <Icon name={seen ? "check" : "eye"} class="h-[14px] w-[14px] max-[560px]:w-[15px]" />
            {i18n.t(
              seen
                ? "modal.seenKnown"
                : item.type === "music"
                  ? "modal.seenMusic"
                  : "modal.seenVideo",
            )}
          </button>
        </div>
      </div>
    </div>

    <div class="px-[34px] pb-[29px] max-[560px]:px-[19px] max-[560px]:pb-[23px]">
      <div class="mb-5 rounded-[10px] border border-[#4d335f] bg-[#291b34] px-5 py-[17px] max-[560px]:mb-[17px] max-[560px]:p-[14px]">
        <h3 class="mb-2 flex items-center gap-[7px] text-[0.785rem] text-[#d1b0ec] max-[560px]:text-[0.74rem]">
          <Icon name="sparkles" class="h-[15px] w-[15px]" />
          {i18n.t(item.match ? "modal.whyThisTitle" : "modal.whatResonates")}
        </h3>
        {#each reasons as r (r)}
          <p class="text-[0.714rem] leading-[1.9] text-[#ad93c2] max-[560px]:text-[0.67rem]">{r}</p>
        {/each}
        <small class="mt-[7px] block text-[0.571rem] text-[#80638f]">
          {i18n.t("modal.matchHint")}
        </small>
      </div>

      <div class="mb-[19px] flex flex-wrap items-center justify-between gap-[15px] border-b border-[#37223f] pb-5 max-[560px]:items-start max-[560px]:gap-5">
        <div>
          <h3 class="text-[0.785rem] font-semibold max-[560px]:text-[0.72rem]">
            {rating
              ? i18n.t("modal.yourRatingTitle", { rating })
              : i18n.t("modal.askRatingTitle")}
          </h3>
          <p class="mt-[6px] text-[0.643rem] text-[#92769e] max-[560px]:text-[0.62rem] max-[560px]:leading-[1.8]">
            {i18n.t("modal.ratingHelp")}
          </p>
        </div>

        <div class="flex flex-wrap items-center justify-end gap-[10px]">
          <StarRating
            title={item.title}
            {rating}
            onrate={(n) => store.rateItem(item.id, n)}
          />
          {#if rating > 0}
            <button
              type="button"
              class="text-[0.571rem] text-[#a182b0]"
              onclick={() => store.rateItem(item.id, 0)}
            >
              {i18n.t("modal.clearRating")}
            </button>
          {/if}
        </div>
      </div>

      {#if item.type !== "music"}
        <div
          class="relative flex min-h-[180px] flex-col items-center justify-center gap-[10px] overflow-hidden rounded-[10px] border border-[#38243f] bg-[#0c0911] px-[15px] py-[25px]"
        >
          <img
            src={asset(item.image)}
            alt=""
            onerror={fallbackCover}
            class="absolute inset-0 h-full w-full object-cover blur-[4px] brightness-[0.21]"
          />
          {#if trailerUnavailable}
            <div class="relative z-[1] max-w-[420px] p-5 text-center">
              <Icon name="play" class="mb-[10px] h-7 w-7 text-[#b990d9]" />
              <h3 class="text-[0.857rem] text-[#d6bfe6] max-[560px]:text-[0.8rem]">
                {i18n.t("modal.trailerUnavailableTitle")}
              </h3>
              <p class="mt-[7px] text-[0.714rem] leading-[1.9] text-[#9b82ae] max-[560px]:text-[0.68rem]">
                {i18n.t("modal.trailerUnavailableBody")}
              </p>
            </div>
          {:else}
            <button
              type="button"
              aria-label={i18n.t("modal.trailerOpenAria")}
              class="relative z-[1] grid h-[45px] w-[45px] place-items-center rounded-full border border-[#b48bdc7c] bg-[#b38ae244] text-[#f0ddff] hover:bg-[#b38ae299]"
              onclick={() => (trailerUnavailable = true)}
            >
              <Icon name="play" class="ml-[3px] h-[17px] w-[17px] [&_path]:fill-current" />
            </button>
            <span class="relative z-[1] text-[0.714rem] font-semibold text-[#cbb3dc]">
              {i18n.t("modal.trailerLabel", { title: item.title })}
            </span>
          {/if}
        </div>
      {/if}

      <button type="button" class="secondary-button mt-5 w-full" onclick={findSimilar}>
        <Icon name="sparkles" class="h-[14px] w-[14px]" />
        {i18n.t("modal.findSimilar")}
        <Icon name="arrow" class="h-[14px] w-[14px]" />
      </button>
    </div>
  </dialog>
{/if}
