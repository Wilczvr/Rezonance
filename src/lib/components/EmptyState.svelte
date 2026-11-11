<script lang="ts">
  import Icon from "./Icon.svelte";

  interface Props {
    icon: string;
    title: string;
    text: string;
    actionLabel?: string;
    onaction?: () => void;
  }

  let { icon, title, text, actionLabel, onaction }: Props = $props();
</script>

<div
  class="col-span-full rounded-[13px] border border-dashed border-[#393042] bg-[#15101b] px-[22px] py-[55px] text-center max-[560px]:px-5 max-[560px]:py-10"
>
  <div
    class="mx-auto mb-[17px] grid h-[54px] w-[54px] place-items-center rounded-[17px] border border-[#4b365d] bg-[#30203c] text-[#ba96dc]"
  >
    <Icon name={icon} class="h-[26px] w-[26px]" />
  </div>
  <h3 class="text-[1.214rem] tracking-[-0.4px] max-[560px]:text-[1.1rem] max-[560px]:leading-[1.5]">
    {title}
  </h3>
  <p
    class="mx-auto mt-[9px] mb-5 max-w-[390px] text-[0.785rem] leading-[1.9] text-[#a490b4] max-[560px]:text-[0.73rem]"
  >
    {text}
  </p>
  {#if actionLabel && onaction}
    <button type="button" class="secondary-button" onclick={onaction}>
      {actionLabel}
      <Icon name="arrow" class="h-[14px] w-[14px]" />
    </button>
  {/if}
</div>
