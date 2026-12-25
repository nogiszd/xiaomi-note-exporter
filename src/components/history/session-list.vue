<script setup lang="ts">
import {
  Ban,
  CircleCheck,
  CircleX,
  Eye,
  FileText,
  FolderOpen,
  Image,
  LoaderCircle,
  Trash2,
} from "@lucide/vue";
import type { Session } from "@/types";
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
  AlertDialogTrigger,
} from "@/components/ui/alert-dialog";
import { Switch } from "@/components/ui/switch";
import { Label } from "@/components/ui/label";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/ui/tooltip";

const props = defineProps<{
  sessions: Session[];
}>();

const deleteFilesBySession = reactive<Record<string, boolean>>({});
const sessionsStore = useSessionsStore();
const exportStore = useExportStore();
const router = useRouter();

function viewSession(sessionId: string) {
  if (exportStore.isRunning) {
    return;
  }
  void router.push(`/viewer/${sessionId}`);
}

async function openFolder(path: string) {
  await openInExplorer(path);
}

const days = computed(() => {
  const groups: { label: string; sessions: Session[] }[] = [];
  for (const session of props.sessions) {
    const label = formatDay(session.startedAt);
    const last = groups[groups.length - 1];
    if (last?.label === label) {
      last.sessions.push(session);
    } else {
      groups.push({ label, sessions: [session] });
    }
  }
  return groups;
});

function formatDay(value: string) {
  const parsed = new Date(value);
  if (Number.isNaN(parsed.getTime())) {
    return "Unknown date";
  }
  return parsed.toLocaleDateString("en-GB", {
    weekday: "long",
    day: "numeric",
    month: "long",
    year: "numeric",
  });
}

function formatTime(value: string) {
  const parsed = new Date(value);
  if (Number.isNaN(parsed.getTime())) {
    return value;
  }
  return parsed.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
}

function pluralize(count: number, noun: string) {
  return `${count} ${noun}${count === 1 ? "" : "s"}`;
}

const statusMeta: Record<Session["status"], { icon: unknown; class: string }> =
  {
    completed: { icon: CircleCheck, class: "text-success" },
    running: { icon: LoaderCircle, class: "text-foreground" },
    error: { icon: CircleX, class: "text-destructive" },
    cancelled: { icon: Ban, class: "text-muted-foreground" },
  };

async function removeSession(sessionId: string) {
  const deleteFiles = deleteFilesBySession[sessionId] ?? false;
  await sessionsStore.remove(sessionId, deleteFiles);
  deleteFilesBySession[sessionId] = false;
}
</script>

<template>
  <div
    v-if="sessions.length === 0"
    class="grid justify-items-start gap-4 rounded-2xl bg-muted p-8"
  >
    <h2 class="font-display text-xl font-semibold">No exports yet</h2>
    <Button as-child>
      <RouterLink to="/export">New export</RouterLink>
    </Button>
  </div>

  <TooltipProvider v-else disable-hoverable-content ignore-non-keyboard-focus>
    <div class="grid gap-8">
      <section v-for="day in days" :key="day.label">
        <h2
          class="sticky top-0 z-10 border-b bg-background pb-2 font-display text-lg font-semibold"
        >
          {{ day.label }}
        </h2>
        <ul class="divide-y border-b">
          <li
            v-for="session in day.sessions"
            :key="session.id"
            class="flex flex-wrap items-center gap-x-6 gap-y-3 py-4"
          >
            <time
              :datetime="session.startedAt"
              class="w-16 shrink-0 self-start text-sm leading-6 text-muted-foreground tabular-nums"
              >{{ formatTime(session.startedAt) }}</time
            >
            <div
              class="grid min-w-0 flex-1 gap-0.5 max-lg:basis-[calc(100%-5.5rem)]"
            >
              <p class="flex flex-wrap gap-x-5 leading-6 font-medium">
                <span class="flex items-center gap-2">
                  <FileText class="size-4 text-muted-foreground" />
                  {{ pluralize(session.notesCount, "note") }}
                </span>
                <span
                  v-if="session.imagesCount > 0"
                  class="flex items-center gap-2"
                >
                  <Image class="size-4 text-muted-foreground" />
                  {{ pluralize(session.imagesCount, "image") }}
                </span>
              </p>
              <p
                class="truncate text-sm text-muted-foreground select-text"
                :title="session.outputPath"
              >
                {{ session.outputPath }}
              </p>
              <p
                v-if="session.errorMessage"
                class="text-sm text-destructive select-text"
              >
                {{ session.errorMessage }}
              </p>
            </div>
            <div class="w-28 shrink-0 text-sm max-lg:ml-22">
              <p class="truncate leading-6" :title="session.domain">
                {{ session.domain }}
              </p>
              <p class="text-muted-foreground">
                {{ session.splitMode ? "Separate files" : "Single file" }}
              </p>
            </div>
            <span
              class="flex w-28 shrink-0 items-center gap-1.5 text-sm font-medium"
              :class="statusMeta[session.status].class"
            >
              <component :is="statusMeta[session.status].icon" class="size-4" />
              {{ firstLetterToUpperCase(session.status) }}
            </span>
            <div class="flex shrink-0 gap-1">
              <Tooltip>
                <TooltipTrigger as-child>
                  <Button
                    size="icon"
                    variant="ghost"
                    type="button"
                    aria-label="View files"
                    :disabled="exportStore.isRunning"
                    @click="viewSession(session.id)"
                  >
                    <Eye />
                  </Button>
                </TooltipTrigger>
                <TooltipContent>View files</TooltipContent>
              </Tooltip>

              <Tooltip>
                <TooltipTrigger as-child>
                  <Button
                    size="icon"
                    variant="ghost"
                    type="button"
                    aria-label="Open folder"
                    @click="openFolder(session.outputPath)"
                  >
                    <FolderOpen />
                  </Button>
                </TooltipTrigger>
                <TooltipContent>Open folder</TooltipContent>
              </Tooltip>

              <AlertDialog>
                <Tooltip>
                  <TooltipTrigger as-child>
                    <AlertDialogTrigger as-child>
                      <Button
                        size="icon"
                        variant="ghost"
                        type="button"
                        aria-label="Delete export"
                        class="hover:bg-destructive/10 hover:text-destructive dark:hover:bg-destructive/15"
                      >
                        <Trash2 />
                      </Button>
                    </AlertDialogTrigger>
                  </TooltipTrigger>
                  <TooltipContent>Delete export</TooltipContent>
                </Tooltip>
                <AlertDialogContent>
                  <AlertDialogHeader>
                    <AlertDialogTitle>Delete export?</AlertDialogTitle>
                    <AlertDialogDescription>
                      This removes the export from history.
                    </AlertDialogDescription>
                  </AlertDialogHeader>

                  <div class="flex items-center justify-between gap-3 py-2">
                    <Label :for="`delete-files-${session.id}`"
                      >Delete exported files too</Label
                    >
                    <Switch
                      :id="`delete-files-${session.id}`"
                      :model-value="deleteFilesBySession[session.id] ?? false"
                      @update:model-value="
                        deleteFilesBySession[session.id] = Boolean($event)
                      "
                    />
                  </div>

                  <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <AlertDialogAction
                      class="bg-destructive text-white hover:bg-destructive/90 dark:bg-destructive/60"
                      @click="removeSession(session.id)"
                      >Delete</AlertDialogAction
                    >
                  </AlertDialogFooter>
                </AlertDialogContent>
              </AlertDialog>
            </div>
          </li>
        </ul>
      </section>
    </div>
  </TooltipProvider>
</template>
