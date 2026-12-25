import { getVersion } from "@tauri-apps/api/app";
import { listen } from "@tauri-apps/api/event";

interface UpdateState {
  currentVersion: string;
  latestVersion: string;
  checking: boolean;
  errorMessage: string;
  hasChecked: boolean;
  launchChecked: boolean;
  launchDialogOpen: boolean;
  installing: boolean;
  downloadPercent: number;
  installError: string;
}

export const useUpdateStore = defineStore("update", {
  state: (): UpdateState => ({
    currentVersion: "",
    latestVersion: "",
    checking: false,
    errorMessage: "",
    hasChecked: false,
    launchChecked: false,
    launchDialogOpen: false,
    installing: false,
    downloadPercent: 0,
    installError: "",
  }),
  getters: {
    normalizedCurrentVersion(state): string {
      return normalizeVersion(state.currentVersion);
    },
    normalizedLatestVersion(state): string {
      return normalizeVersion(state.latestVersion);
    },
    comparisonResult(): number | null {
      if (!this.normalizedCurrentVersion || !this.normalizedLatestVersion) {
        return null;
      }

      return compareVersions(
        this.normalizedCurrentVersion,
        this.normalizedLatestVersion,
      );
    },
    hasUpdate(): boolean {
      return this.comparisonResult !== null && this.comparisonResult < 0;
    },
    canInstall(): boolean {
      // other systems get the release page, there is no installer to run
      return this.hasUpdate && navigator.userAgent.includes("Windows");
    },
    installSummary(state): string {
      return state.downloadPercent < 100
        ? `Downloading ${state.downloadPercent}%`
        : "Starting the installer...";
    },
    upToDate(): boolean {
      return this.comparisonResult !== null && this.comparisonResult >= 0;
    },
  },
  actions: {
    async loadCurrentVersion() {
      if (this.currentVersion) {
        return;
      }

      try {
        this.currentVersion = normalizeVersion(await getVersion());
      } catch {
        this.currentVersion = "unknown";
      }
    },
    async checkUpdates() {
      if (this.checking || this.installing) {
        return;
      }

      this.checking = true;
      this.hasChecked = false;
      this.errorMessage = "";
      this.installError = "";

      try {
        await this.loadCurrentVersion();
        this.latestVersion = normalizeVersion(
          await checkLatestReleaseVersion(),
        );
        this.hasChecked = true;
      } catch (error) {
        this.errorMessage =
          error instanceof Error
            ? error.message
            : "Failed to check for updates.";
      } finally {
        this.checking = false;
      }
    },
    async install() {
      if (this.installing) {
        return;
      }

      this.installing = true;
      this.downloadPercent = 0;
      this.installError = "";
      let stopListening: (() => void) | undefined;

      try {
        stopListening = await listen<number>("update:progress", (event) => {
          this.downloadPercent = event.payload;
        });
        // the app closes once the installer has started
        await installUpdate();
      } catch (error) {
        this.installError =
          error instanceof Error ? error.message : String(error);
        this.installing = false;
      } finally {
        stopListening?.();
      }
    },
    async checkUpdatesOnLaunch() {
      if (this.launchChecked) {
        return;
      }

      this.launchChecked = true;
      await this.checkUpdates();
      if (this.hasUpdate) {
        this.launchDialogOpen = true;
      }
    },
    setLaunchDialogOpen(value: boolean) {
      this.launchDialogOpen = value;
    },
  },
});
