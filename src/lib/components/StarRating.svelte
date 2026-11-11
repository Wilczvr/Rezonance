<script lang="ts">
  import Icon from "./Icon.svelte";
  import { i18n } from "../i18n/index.svelte";

  interface Props {
    title: string;
    rating: number;
    compact?: boolean;
    onrate: (rating: number) => void;
  }

  let { title, rating, compact = false, onrate }: Props = $props();
</script>

<div class="flex items-center gap-0.5" role="group" aria-label={i18n.t("taste.starGroupAria")}>
  {#each [1, 2, 3, 4, 5] as n (n)}
    <button
      type="button"
      class="leading-none transition-colors {compact ? 'p-0.5' : 'p-[3px]'} {n <= rating
        ? 'text-[#d4b078]'
        : 'text-[#4c3a56] hover:text-[#f6d79d]'}"
      aria-label={i18n.t("taste.rateAria", { title, rating: n })}
      aria-pressed={n === rating}
      data-rating={n}
      onclick={() => onrate(n)}
    >
      <Icon
        name="star"
        class="{compact ? 'h-[13px] w-[13px] max-[560px]:h-3 max-[560px]:w-3' : 'h-[17px] w-[17px] max-[560px]:h-[15px] max-[560px]:w-[15px]'} {n <=
        rating
          ? '[&_path]:fill-[#d4b078]'
          : ''}"
      />
    </button>
  {/each}
</div>
