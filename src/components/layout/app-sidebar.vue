<script setup lang="ts">
import {
  Ban,
  CheckCircle2,
  CircleHelp,
  CircleX,
  Download,
  FileJson2,
  History,
  LoaderCircle,
  Play,
  Settings,
} from "@lucide/vue";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from "@/components/ui/sidebar";
import AppAbout from "@/components/layout/app-about.vue";
import logo from "@/assets/logo.png";

const router = useRouter();
const route = useRoute();
const exportStore = useExportStore();
const { open, setOpen, isMobile } = useSidebar();
const SIDEBAR_STORAGE_KEY = "xne.sidebar.open";
const isAboutOpen = ref(false);

type NavItem =
  | {
      type: "route";
      to: string;
      /** Another route that belongs to this section. */
      also?: string;
      label: string;
      icon: unknown;
    }
  | {
      type: "action";
      label: string;
      icon: unknown;
      onClick: () => void;
    };

const navButtonClass =
  "h-9 gap-2.5 px-2.5 data-[active=true]:bg-background data-[active=true]:text-foreground data-[active=true]:shadow-xs data-[active=true]:hover:bg-background data-[active=true]:[&>svg]:text-sidebar-ring";

const primaryNavItems: NavItem[] = [
  { type: "route", to: "/export", label: "Export", icon: Download },
  {
    type: "route",
    to: "/history",
    also: "/viewer",
    label: "History",
    icon: History,
  },
  { type: "route", to: "/converter", label: "Converter", icon: FileJson2 },
];

const secondaryNavItems: NavItem[] = [
  { type: "route", to: "/settings", label: "Settings", icon: Settings },
  {
    type: "action",
    label: "About",
    icon: CircleHelp,
    onClick: () => {
      isAboutOpen.value = true;
    },
  },
];

const navGroups = [primaryNavItems, secondaryNavItems];

const statusLabel = computed(() => exportStore.statusText || "Idle");
const showStatus = computed(() => statusLabel.value !== "Idle");
const statusMeta = computed(() => {
  const normalized = statusLabel.value.toLowerCase();

  if (
    exportStore.isRunning ||
    normalized.startsWith("starting") ||
    normalized.startsWith("exporting")
  ) {
    return {
      icon: LoaderCircle,
      iconClass: "size-4! animate-spin motion-reduce:animate-none",
    };
  }

  if (normalized.startsWith("completed")) {
    return { icon: CheckCircle2, iconClass: "size-4! text-success" };
  }

  if (normalized.startsWith("cancel")) {
    return { icon: Ban, iconClass: "size-4! text-muted-foreground" };
  }

  if (normalized.startsWith("error")) {
    return { icon: CircleX, iconClass: "size-4! text-destructive" };
  }

  return { icon: Play, iconClass: "size-4! text-muted-foreground" };
});

function isActive(item: Extract<NavItem, { type: "route" }>) {
  return (
    route.path.startsWith(item.to) ||
    (item.also !== undefined && route.path.startsWith(item.also))
  );
}

function goToExport() {
  void router.push("/export");
}

function readStoredSidebarOpen(): boolean | null {
  try {
    const raw = window.localStorage.getItem(SIDEBAR_STORAGE_KEY);
    if (raw === "true") {
      return true;
    }
    if (raw === "false") {
      return false;
    }
    return null;
  } catch {
    return null;
  }
}

function persistSidebarOpen(value: boolean) {
  try {
    window.localStorage.setItem(SIDEBAR_STORAGE_KEY, String(value));
  } catch {}
}

onMounted(() => {
  if (isMobile.value) {
    return;
  }

  const stored = readStoredSidebarOpen();
  if (stored === null) {
    persistSidebarOpen(open.value);
    return;
  }

  setOpen(stored);
});

watch(open, (value) => {
  if (isMobile.value) {
    return;
  }
  persistSidebarOpen(value);
});
</script>

<template>
  <Sidebar collapsible="icon" variant="sidebar" class="border-none!">
    <SidebarHeader class="pt-4">
      <div
        data-tauri-drag-region
        class="flex h-10 items-center gap-2.5 px-1 select-none group-data-[collapsible=icon]:px-0"
      >
        <img :src="logo" alt="" class="pointer-events-none size-8 shrink-0 rounded-[0.6rem]" />
        <span
          class="pointer-events-none truncate font-display text-base font-semibold tracking-tight text-foreground group-data-[collapsible=icon]:hidden"
          >Xiaomi Note Exporter</span
        >
      </div>
    </SidebarHeader>

    <SidebarContent class="justify-between">
      <SidebarGroup v-for="(items, index) in navGroups" :key="index">
        <SidebarGroupContent>
          <SidebarMenu>
            <SidebarMenuItem v-for="item in items" :key="item.label">
              <SidebarMenuButton
                v-if="item.type === 'route'"
                as-child
                :is-active="isActive(item)"
                :tooltip="item.label"
                :class="navButtonClass"
              >
                <RouterLink :to="item.to">
                  <component :is="item.icon" />
                  <span>{{ item.label }}</span>
                </RouterLink>
              </SidebarMenuButton>
              <SidebarMenuButton
                v-else
                :tooltip="item.label"
                :class="navButtonClass"
                @click="item.onClick"
              >
                <component :is="item.icon" />
                <span>{{ item.label }}</span>
              </SidebarMenuButton>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroupContent>
      </SidebarGroup>
    </SidebarContent>

    <SidebarFooter v-if="showStatus" class="pb-3">
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton
            :tooltip="statusLabel"
            :class="navButtonClass"
            @click="goToExport"
          >
            <component :is="statusMeta.icon" :class="statusMeta.iconClass" />
            <span class="tabular-nums">{{ statusLabel }}</span>
          </SidebarMenuButton>
        </SidebarMenuItem>
      </SidebarMenu>
    </SidebarFooter>
  </Sidebar>

  <AppAbout v-model:open="isAboutOpen" />
</template>
