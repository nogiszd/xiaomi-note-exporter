<script setup lang="ts">
import { convertFileSrc } from "@tauri-apps/api/core";
import { MdEditor } from "md-editor-v3";
import { ChevronLeft, FileJson2, Save } from "@lucide/vue";

import type { FileEntry } from "@/types";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ScrollArea } from "@/components/ui/scroll-area";

import "md-editor-v3/lib/style.css";

const route = useRoute();
const router = useRouter();
const sessionsStore = useSessionsStore();
const settingsStore = useSettingsStore();

const files = ref<FileEntry[]>([]);
const activeFilePath = ref("");
const content = ref("");
const loading = ref(false);
const errorMessage = ref("");
const saveStatus = ref("");
const editorTheme = computed(() =>
  settingsStore.isDarkTheme ? "dark" : "light",
);

const sessionId = computed(() => {
  const param = route.params.sessionId;
  return typeof param === "string" ? param : "";
});

const SEARCH_THRESHOLD = 10;
const search = ref("");
const visibleFiles = computed(() => {
  const query = search.value.trim().toLowerCase();
  return query
    ? files.value.filter((entry) =>
        displayName(entry).toLowerCase().includes(query),
      )
    : files.value;
});

function displayName(entry: FileEntry) {
  return entry.name.replace(/\.md$/i, "");
}

const activeFile = computed(
  () =>
    files.value.find((entry) => entry.path === activeFilePath.value) || null,
);

function resolveImageSource(src: string) {
  const raw = src.trim();
  if (!raw || isRemoteOrSpecialSource(raw)) {
    return raw;
  }

  const decoded = (() => {
    try {
      return decodeURIComponent(raw);
    } catch {
      return raw;
    }
  })();

  const isAbsolutePath =
    /^[a-zA-Z]:[\\/]/.test(decoded) ||
    decoded.startsWith("/") ||
    decoded.startsWith("\\");

  const resolvedPath =
    isAbsolutePath || !activeFilePath.value
      ? toNativeFilePath(decoded)
      : resolveRelativePath(activeFilePath.value, decoded);

  return convertFileSrc(resolvedPath);
}

function sanitizePreviewHtml(html: string) {
  const document = new DOMParser().parseFromString(html, "text/html");
  for (const image of document.querySelectorAll("img[src]")) {
    const source = image.getAttribute("src") ?? "";
    image.setAttribute("src", resolveImageSource(source));
  }
  return document.body.innerHTML;
}

async function loadActiveFile() {
  if (!activeFilePath.value) {
    content.value = "";
    return;
  }
  content.value = await readExportFile(activeFilePath.value);
}

async function loadSessionFiles() {
  if (!sessionId.value) {
    files.value = [];
    return;
  }

  loading.value = true;
  errorMessage.value = "";
  saveStatus.value = "";
  search.value = "";

  try {
    const session = await sessionsStore.findById(sessionId.value);
    if (!session) {
      files.value = [];
      return;
    }

    try {
      const entries = await listExportFiles(session.outputPath);
      files.value = entries.filter((entry) =>
        entry.name.toLowerCase().endsWith(".md"),
      );
    } catch {
      const fallbackName =
        session.outputPath.split(/[\\/]/).pop() || session.outputPath;
      files.value = fallbackName.toLowerCase().endsWith(".md")
        ? [{ name: fallbackName, path: session.outputPath }]
        : [];
    }

    activeFilePath.value = files.value[0]?.path || "";
    await loadActiveFile();
  } catch (error) {
    errorMessage.value =
      error instanceof Error ? error.message : "Failed to load files.";
  } finally {
    loading.value = false;
  }
}

async function saveFile() {
  if (!activeFilePath.value) {
    return;
  }

  saveStatus.value = "Saving...";
  try {
    await writeExportFile(activeFilePath.value, content.value);
    saveStatus.value = "Saved.";
  } catch (error) {
    saveStatus.value = error instanceof Error ? error.message : "Save failed.";
  }
}

function goToConverter() {
  void router.push({
    name: "converter",
    query: activeFilePath.value ? { sourcePath: activeFilePath.value } : {},
  });
}

watch(
  () => sessionId.value,
  () => {
    void loadSessionFiles();
  },
);

onMounted(() => {
  void loadSessionFiles();
});
</script>

<template>
  <section
    class="grid h-full min-h-0 grid-rows-[10rem_minmax(0,1fr)] gap-6 lg:grid-cols-[240px_minmax(0,1fr)] lg:grid-rows-1"
  >
    <div class="flex h-full min-h-0 flex-col gap-3">
      <Input
        v-if="files.length > SEARCH_THRESHOLD"
        v-model="search"
        type="search"
        name="search"
        placeholder="Search"
        aria-label="Search files"
        class="shrink-0"
      />
      <p
        v-if="search && visibleFiles.length === 0"
        class="px-3 text-sm text-muted-foreground"
      >
        No matches
      </p>
      <ScrollArea
        class="min-h-0 flex-1 [&_[data-slot=scroll-area-scrollbar]]:w-1.5"
      >
        <div class="grid gap-1 p-0.5 pr-2.5">
          <Button
            v-for="entry in visibleFiles"
            :key="entry.path"
            type="button"
            :variant="entry.path === activeFilePath ? 'secondary' : 'ghost'"
            :aria-current="entry.path === activeFilePath ? 'true' : undefined"
            :title="entry.name"
            class="min-w-0 justify-start px-3 font-normal aria-[current=true]:font-medium"
            @click="
              activeFilePath = entry.path;
              loadActiveFile();
            "
          >
            <span class="truncate">{{ displayName(entry) }}</span>
          </Button>
        </div>
      </ScrollArea>
    </div>

    <div class="flex h-full min-h-0 flex-col gap-4">
      <div class="flex flex-wrap items-center gap-2">
        <Button type="button" :disabled="!activeFile" @click="saveFile">
          <Save />
          Save
        </Button>
        <Button type="button" variant="outline" @click="goToConverter">
          <FileJson2 />
          Convert to JSON
        </Button>
        <span
          v-if="saveStatus"
          role="status"
          class="text-sm text-muted-foreground"
        >
          {{ saveStatus }}
        </span>
        <Button
          type="button"
          variant="ghost"
          class="ml-auto"
          @click="router.back()"
        >
          <ChevronLeft /> Go back
        </Button>
      </div>

      <p v-if="loading" class="text-muted-foreground">Loading files...</p>
      <p
        v-else-if="errorMessage"
        role="alert"
        class="rounded-xl bg-destructive/10 p-4 text-sm text-destructive"
      >
        {{ errorMessage }}
      </p>
      <p v-else-if="!activeFile" class="text-muted-foreground">
        No files found.
      </p>
      <div v-else class="min-h-0 flex-1">
        <MdEditor
          v-model="content"
          :theme="editorTheme"
          preview-theme="github"
          code-theme="atom"
          language="en-US"
          :sanitize="sanitizePreviewHtml"
          :toolbars-exclude="['fullscreen', 'save', 'htmlPreview', 'github']"
          :style="{ height: '100%', borderRadius: 'var(--radius)' }"
          @on-save="saveFile"
        />
      </div>
    </div>
  </section>
</template>
