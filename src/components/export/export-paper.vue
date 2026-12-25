<script setup lang="ts">
import PenIcon from "@/components/pen-icon.vue";

const props = withDefaults(
  defineProps<{
    heading: string;
    detail?: string;
    progress?: number;
    writing?: boolean;
    done?: boolean;
  }>(),
  {
    detail: "",
    progress: 0,
    writing: false,
    done: false,
  },
);

const headingStart = computed(() =>
  props.heading.slice(0, props.heading.lastIndexOf(" ") + 1),
);
const headingEnd = computed(() =>
  props.heading.slice(props.heading.lastIndexOf(" ") + 1),
);

// animate only when the export finishes while this page is open
const justFinished = ref(false);
watch(
  () => props.done,
  (done) => {
    justFinished.value = done;
  },
);

const written = computed(() => Math.min(100, Math.max(0, props.progress)));
</script>

<template>
  <section
    class="relative overflow-hidden rounded-2xl bg-paper px-6 pt-6 pb-8 text-paper-ink md:px-8"
  >
    <div class="flex flex-wrap items-end justify-between gap-x-10 gap-y-4">
      <div class="grid gap-1.5" aria-live="polite">
        <h2
          class="max-w-[40ch] font-display text-3xl leading-[1.1] font-semibold tracking-tight text-balance"
        >
          <template v-if="done"
            >{{ headingStart
            }}<span class="relative inline-block"
              >{{ headingEnd
              }}<svg
                viewBox="0 0 100 10"
                preserveAspectRatio="none"
                class="absolute -bottom-2 left-0 h-2.5 w-full"
                :class="{ 'underline-draw': justFinished }"
                aria-hidden="true"
              >
                <path
                  d="M1 6 C22 2 48 2 62 4 S88 7 99 3"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2.5"
                  stroke-linecap="round"
                  vector-effect="non-scaling-stroke"
                /></svg></span
          ></template>
          <template v-else>{{ heading }}</template>
        </h2>
        <p v-if="detail" class="max-w-[75ch]">{{ detail }}</p>
      </div>
      <slot />
    </div>

    <div
      class="mt-13 flex items-end gap-4"
      role="progressbar"
      aria-label="Export progress"
      aria-valuemin="0"
      aria-valuemax="100"
      :aria-valuenow="written"
    >
      <span
        class="-mb-[7px] size-4 shrink-0 rounded-full border-4 border-paper-rule"
      />
      <div class="relative h-6 flex-1 border-b-3 border-paper-rule">
        <div
          class="handwriting absolute bottom-0 left-0 h-5 bg-paper-ink transition-[width] duration-500 ease-out motion-reduce:transition-none"
          :style="{ width: `${written}%` }"
        />
        <div
          class="absolute bottom-0.5 transition-[left] duration-500 ease-out motion-reduce:transition-none"
          :style="{ left: `${written}%` }"
        >
          <PenIcon
            class="pen block size-16"
            :class="{
              'pen-writing': writing,
              'pen-lifted': done,
              'pen-lift': justFinished,
            }"
          />
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.pen {
  transform-origin: 0 100%;
}

/* moves back over the text, so the card does not cut the pen off */
.pen-lifted {
  transform: translate(-68px, -18px) rotate(10deg);
}

@media (prefers-reduced-motion: no-preference) {
  .pen-lift {
    animation: lift 0.5s 0.5s ease-out backwards;
  }

  .underline-draw {
    animation: draw 0.5s 0.9s ease-out backwards;
  }

  .pen-writing {
    animation: write 0.7s ease-in-out infinite alternate;
  }
}

@keyframes lift {
  from {
    transform: none;
  }
}

@keyframes draw {
  from {
    clip-path: inset(0 100% 0 0);
  }
}

@keyframes write {
  from {
    transform: translateY(0) rotate(0deg);
  }
  50% {
    transform: translateY(-9px) rotate(-2deg);
  }
  to {
    transform: translateY(-1px) rotate(2deg);
  }
}
</style>
