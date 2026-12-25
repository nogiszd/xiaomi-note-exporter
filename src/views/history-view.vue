<script setup lang="ts">
import { RefreshCw } from "@lucide/vue";
import { Button } from "@/components/ui/button";
import SessionList from "@/components/history/session-list.vue";

const sessionsStore = useSessionsStore();

onMounted(() => {
  void sessionsStore.refresh();
});
</script>

<template>
  <section class="mx-auto grid w-full max-w-6xl gap-6">
    <Teleport defer to="#header-actions">
      <Button
        variant="outline"
        size="sm"
        type="button"
        :disabled="sessionsStore.loading"
        @click="sessionsStore.refresh()"
      >
        <RefreshCw />
        {{ sessionsStore.loading ? "Refreshing..." : "Refresh" }}
      </Button>
    </Teleport>

    <p
      v-if="sessionsStore.error"
      role="alert"
      class="rounded-xl bg-destructive/10 p-4 text-sm text-destructive"
    >
      {{ sessionsStore.error }}
    </p>

    <SessionList :sessions="sessionsStore.items" />
  </section>
</template>
