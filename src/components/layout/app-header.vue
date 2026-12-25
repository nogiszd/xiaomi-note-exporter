<script setup lang="ts">
import { SidebarTrigger } from "@/components/ui/sidebar";

const route = useRoute();

const title = computed(() => {
  if (route.path.startsWith("/export")) {
    return "Export notes";
  }
  if (route.path.startsWith("/history")) {
    return "History";
  }
  if (route.path.startsWith("/converter")) {
    return "Convert Markdown to JSON";
  }
  if (route.path.startsWith("/viewer")) {
    return "Exported files";
  }
  if (route.path.startsWith("/settings")) {
    return "Settings";
  }
  return "Xiaomi Note Exporter";
});
</script>

<template>
  <header
    class="shrink-0 overflow-hidden px-5 py-5 [scrollbar-gutter:stable] select-none md:px-8"
  >
    <div
      class="mx-auto flex items-center gap-3"
      :class="{ 'max-w-6xl': !route.path.startsWith('/viewer') }"
    >
      <SidebarTrigger class="-ml-1.5 text-muted-foreground" />
      <h1 class="font-display text-2xl font-semibold tracking-tight">
        {{ title }}
      </h1>
      <!-- views teleport their buttons here -->
      <div id="header-actions" class="ml-auto flex gap-2" />
    </div>
  </header>
</template>
