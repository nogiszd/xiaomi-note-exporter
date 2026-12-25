<script setup lang="ts">
import { openUrl } from "@tauri-apps/plugin-opener";
import { Progress } from "@/components/ui/progress";
import { Button } from "@/components/ui/button";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";

const updateStore = useUpdateStore();
const exportStore = useExportStore();
const {
  launchDialogOpen,
  canInstall,
  installing,
  installError,
  installSummary,
  downloadPercent,
  normalizedCurrentVersion,
  normalizedLatestVersion,
} = storeToRefs(updateStore);

function onOpenChange(value: boolean) {
  if (!installing.value) {
    updateStore.setLaunchDialogOpen(value);
  }
}

async function openLatestReleasePage() {
  await openUrl(RELEASES_LATEST_URL);
}
</script>

<template>
  <AlertDialog :open="launchDialogOpen" @update:open="onOpenChange">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Update available</AlertDialogTitle>
        <AlertDialogDescription>
          A newer version of Xiaomi Note Exporter is available.
        </AlertDialogDescription>
      </AlertDialogHeader>

      <div class="grid gap-1 text-sm">
        <p class="text-muted-foreground">
          Current version: {{ normalizedCurrentVersion || "unknown" }}
        </p>
        <p class="text-muted-foreground">
          Latest version:
          <span class="font-bold">{{ normalizedLatestVersion }}</span>
        </p>
      </div>

      <div v-if="installing" class="grid gap-2 text-sm">
        <p role="status">{{ installSummary }}</p>
        <Progress :model-value="downloadPercent" aria-label="Download" />
      </div>
      <p v-else-if="installError" role="alert" class="text-sm text-destructive">
        {{ installError }}
      </p>

      <AlertDialogFooter>
        <AlertDialogCancel :disabled="installing">Later</AlertDialogCancel>
        <Button
          v-if="canInstall && !installError"
          type="button"
          :disabled="installing || exportStore.isRunning"
          @click="updateStore.install()"
        >
          Install update
        </Button>
        <AlertDialogAction v-else @click="openLatestReleasePage">
          Open latest release
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
