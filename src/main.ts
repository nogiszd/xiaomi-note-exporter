import { createApp } from "vue";
import { createPinia } from "pinia";
import App from "./App.vue";
import router from "./router";
import "./style.css";

const SPLASH_DELAY_MS = 1_500;

function sleep(milliseconds: number): Promise<void> {
  return new Promise((resolve) => {
    window.setTimeout(resolve, milliseconds);
  });
}

// hide the browser context menu ("Reload" etc.), except where text can be edited
const EDITABLE_SELECTOR =
  "input:not([type=checkbox], [type=radio]), textarea, .cm-content";

window.addEventListener("contextmenu", (event) => {
  const target = event.target;
  if (target instanceof Element && target.closest(EDITABLE_SELECTOR)) return;
  event.preventDefault();
});

async function bootstrap() {
  const app = createApp(App);
  const pinia = createPinia();

  try {
    app.use(pinia);
    app.use(router);

    const settingsStore = useSettingsStore(pinia);
    await settingsStore.load();

    await router.isReady();
    app.mount("#app");
  } catch (error) {
    console.error("Failed to bootstrap app", error);
  } finally {
    await sleep(SPLASH_DELAY_MS);

    try {
      await closeSplashscreen();
    } catch (error) {
      console.error("Failed to close splashscreen", error);
    }
  }
}

void bootstrap();
