<script setup lang="ts">
import ExportForm from "@/components/export/export-form.vue";
import ExportPaper from "@/components/export/export-paper.vue";
import ExportProgress from "@/components/export/export-progress.vue";
import type { StartExportPayload } from "@/types";

const exportStore = useExportStore();

const canStart = computed(() => !exportStore.isRunning);
const showProgress = computed(
  () => exportStore.logs.length > 0 && exportStore.statusText !== "Cancelled",
);

const showCounts = computed(() => exportStore.total > 0);

const elapsed = computed(() => {
  const totalSeconds = Math.floor(exportStore.elapsedMs / 1000);
  const minutes = String(Math.floor(totalSeconds / 60)).padStart(2, "0");
  const seconds = String(totalSeconds % 60).padStart(2, "0");
  return `${minutes}:${seconds}`;
});

const counts = computed(() => [
  {
    label: `of ${exportStore.total} notes`,
    value: exportStore.current,
  },
  { label: "images", value: exportStore.imagesCount },
  { label: "elapsed", value: elapsed.value },
]);

const paper = computed(() => {
  if (exportStore.isRunning) {
    return exportStore.total > 0
      ? {
          heading: "Exporting notes",
          detail: "Don't close the Mi Cloud window.",
        }
      : {
          heading: "Waiting for sign-in",
          detail: "Sign in to Mi Cloud in the window that opened.",
        };
  }

  switch (exportStore.statusText) {
    case "Completed":
      return { heading: "Export completed", detail: "" };
    case "Cancelled":
      return { heading: "Export cancelled", detail: "" };
    case "Error":
      return { heading: "Export failed", detail: "See the log for details." };
    default:
      return {
        heading: "New export",
        detail: "Mi Cloud sign-in opens in a separate window.",
      };
  }
});

async function handleStart(payload: StartExportPayload) {
  if (!canStart.value) {
    return;
  }
  await exportStore.start(payload);
}
</script>

<template>
  <section class="mx-auto grid w-full max-w-6xl gap-4">
    <ExportPaper
      :heading="paper.heading"
      :detail="paper.detail"
      :progress="exportStore.progressPercent"
      :writing="exportStore.isRunning && exportStore.total > 0"
      :done="!exportStore.isRunning && exportStore.statusText === 'Completed'"
    >
      <dl v-if="showCounts" class="flex gap-8 tabular-nums">
        <div v-for="count in counts" :key="count.label" class="grid">
          <dt class="order-2 text-sm">{{ count.label }}</dt>
          <dd class="font-display text-3xl leading-tight font-semibold">
            {{ count.value }}
          </dd>
        </div>
      </dl>
    </ExportPaper>
    <ExportProgress v-if="showProgress" />
    <ExportForm v-if="canStart" @start="handleStart" />
  </section>
</template>
