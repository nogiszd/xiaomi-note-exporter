<script setup lang="ts">
import { FolderOpen } from "@lucide/vue";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";

const exportStore = useExportStore();

async function openFolder() {
  if (!exportStore.outputPath) {
    return;
  }
  await openInExplorer(exportStore.outputPath);
}
</script>

<template>
  <div class="grid gap-3">
    <div class="flex min-h-9 items-center justify-between gap-3">
      <h3 class="font-display text-lg font-semibold">Log</h3>
      <Button
        v-if="exportStore.isRunning"
        type="button"
        variant="outline"
        @click="exportStore.cancel()"
      >
        Cancel export
      </Button>
      <Button
        v-else-if="exportStore.outputPath"
        type="button"
        variant="outline"
        @click="openFolder"
      >
        <FolderOpen />
        Open folder
      </Button>
    </div>
    <ScrollArea class="h-64 rounded-xl bg-muted">
      <ul class="grid gap-1.5 p-4 text-sm select-text">
        <li
          v-for="(line, index) in exportStore.logs"
          :key="`${index}-${line}`"
          class="text-muted-foreground first:font-medium first:text-foreground"
        >
          {{ line }}
        </li>
      </ul>
    </ScrollArea>
  </div>
</template>
