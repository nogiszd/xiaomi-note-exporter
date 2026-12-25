<script setup lang="ts">
import ConverterForm from "@/components/converter/converter-form.vue";
import { CircleCheck, FolderOpen } from "@lucide/vue";
import { Button } from "@/components/ui/button";

const busy = ref(false);
const resultPath = ref("");
const errorMessage = ref("");
const route = useRoute();

const initialSourcePath = computed(() => {
  const value = route.query.sourcePath;
  if (typeof value === "string") {
    return value;
  }
  if (Array.isArray(value) && typeof value[0] === "string") {
    return value[0];
  }
  return "";
});

async function handleConvert(sourcePath: string, outputPath: string) {
  busy.value = true;
  resultPath.value = "";
  errorMessage.value = "";
  try {
    resultPath.value = await convertToJson(sourcePath, outputPath);
  } catch (error) {
    errorMessage.value =
      error instanceof Error ? error.message : "Conversion failed.";
  } finally {
    busy.value = false;
  }
}

async function openResult() {
  if (!resultPath.value) {
    return;
  }
  await openInExplorer(resultPath.value);
}
</script>

<template>
  <section class="mx-auto grid w-full max-w-6xl gap-3">
    <p class="text-muted-foreground">
      Converts exported Markdown notes to a JSON file.
    </p>

    <ConverterForm
      :initial-source-path="initialSourcePath"
      :busy="busy"
      @convert="handleConvert"
    />

    <p
      v-if="errorMessage"
      role="alert"
      class="rounded-xl bg-destructive/10 p-4 text-sm text-destructive"
    >
      {{ errorMessage }}
    </p>

    <div
      v-if="resultPath"
      role="status"
      class="flex flex-wrap items-center justify-between gap-4 rounded-xl bg-muted p-4"
    >
      <div class="flex min-w-0 items-start gap-3">
        <CircleCheck class="mt-0.5 size-5 shrink-0 text-success" />
        <div class="min-w-0">
          <p class="font-medium">JSON file created</p>
          <p class="text-sm break-all text-muted-foreground select-text">
            {{ resultPath }}
          </p>
        </div>
      </div>
      <Button type="button" variant="outline" @click="openResult">
        <FolderOpen />
        Open file
      </Button>
    </div>
  </section>
</template>
