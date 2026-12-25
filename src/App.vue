<script setup lang="ts">
import AppSidebar from "@/components/layout/app-sidebar.vue";
import AppHeader from "@/components/layout/app-header.vue";
import AppTitleBar from "@/components/layout/app-title-bar.vue";
import UpdateAvailableDialog from "@/components/update/update-available-dialog.vue";
import { SidebarProvider } from "@/components/ui/sidebar";

const exportStore = useExportStore();
const updateStore = useUpdateStore();

onMounted(() => {
  void exportStore.initializeListeners();
  void updateStore.checkUpdatesOnLaunch();
});
</script>

<template>
  <SidebarProvider class="h-svh">
    <AppSidebar />
    <div class="flex min-h-0 min-w-0 flex-1 flex-col">
      <AppTitleBar />
      <div
        class="mx-2 mb-2 flex min-h-0 flex-1 flex-col overflow-hidden rounded-2xl bg-background shadow-[0_1px_2px_rgb(24_32_47/0.08),0_12px_32px_-16px_rgb(24_32_47/0.25)] md:ml-0"
      >
        <AppHeader />
        <main
          class="flex min-h-0 flex-1 flex-col overflow-auto px-5 pb-8 [scrollbar-gutter:stable] md:px-8"
        >
          <RouterView />
        </main>
      </div>
    </div>
    <UpdateAvailableDialog />
  </SidebarProvider>
</template>
