<script setup lang="ts">
import {
  CircleAlert,
  CircleArrowDown,
  CircleCheck,
  RefreshCw,
} from "@lucide/vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Button } from "@/components/ui/button";

const updateStore = useUpdateStore();
const exportStore = useExportStore();
const {
  checking,
  errorMessage,
  hasChecked,
  hasUpdate,
  upToDate,
  canInstall,
  installing,
  installError,
  installSummary,
  normalizedCurrentVersion,
  normalizedLatestVersion,
} = storeToRefs(updateStore);

const updateSummary = computed(() => {
  if (installing.value) {
    return installSummary.value;
  }
  if (checking.value) {
    return "Checking...";
  }
  if (hasChecked.value && hasUpdate.value) {
    return `Version ${normalizedLatestVersion.value} available`;
  }
  if (hasChecked.value && upToDate.value) {
    return "You have the latest version.";
  }
  return "Not checked yet";
});

const statusIcon = computed(() => {
  if (checking.value) {
    return {
      icon: RefreshCw,
      class:
        "bg-background text-muted-foreground motion-safe:[&>svg]:animate-spin",
    };
  }
  if (errorMessage.value || installError.value) {
    return { icon: CircleAlert, class: "bg-background text-destructive" };
  }
  if (hasChecked.value && hasUpdate.value) {
    return { icon: CircleArrowDown, class: "bg-paper text-paper-ink" };
  }
  if (hasChecked.value && upToDate.value) {
    return { icon: CircleCheck, class: "bg-background text-success" };
  }
  return { icon: RefreshCw, class: "bg-background text-muted-foreground" };
});

async function checkUpdates() {
  await updateStore.checkUpdates();
}

async function openLatestReleasePage() {
  await openUrl(RELEASES_LATEST_URL);
}

onMounted(() => {
  void updateStore.loadCurrentVersion();
});
</script>

<template>
  <section
    class="flex flex-wrap items-center justify-between gap-4 rounded-2xl bg-muted p-6"
  >
    <div class="flex min-w-0 items-center gap-4">
      <span
        class="grid size-12 shrink-0 place-items-center rounded-xl"
        :class="statusIcon.class"
        aria-hidden="true"
      >
        <component :is="statusIcon.icon" class="size-6" />
      </span>
      <div class="grid min-w-0 gap-1">
        <h2 class="font-display text-lg font-semibold">
          Version {{ normalizedCurrentVersion }}
        </h2>
        <p
          v-if="errorMessage || installError"
          role="alert"
          class="text-sm text-destructive"
        >
          {{ errorMessage || installError }}
        </p>
        <p v-else role="status" class="text-sm text-muted-foreground">
          {{ updateSummary }}
        </p>
      </div>
    </div>
    <div class="flex flex-wrap items-center gap-2">
      <Button
        type="button"
        variant="outline"
        :disabled="checking || installing"
        @click="checkUpdates"
      >
        Check for updates
      </Button>
      <Button
        v-if="canInstall"
        type="button"
        class="order-last"
        :disabled="installing || exportStore.isRunning"
        @click="updateStore.install()"
      >
        Install update
      </Button>
      <Button
        type="button"
        :variant="hasUpdate && !canInstall ? 'default' : 'ghost'"
        @click="openLatestReleasePage"
      >
        Open latest release
      </Button>
    </div>
  </section>
</template>
