<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { emitTo, listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, formatClock, MIC_SILENT_MS, type BarState, type BarStatus } from "./api";
import { t } from "./i18n";

// Barra flotante: muestra el tiempo y los controles aunque Dualrec esté minimizado.
// Los botones mandan el mismo evento que los atajos; decide la ventana principal.
const state = ref<BarState | null>(null);
const live = ref<BarStatus | null>(null);
const level = ref(0);

const recording = computed(() => state.value?.phase === "recording");
const paused = computed(() => recording.value && !!live.value?.paused);
const silent = computed(
  () =>
    recording.value && !paused.value && live.value?.mic_peak != null && live.value.mic_silent_ms > MIC_SILENT_MS,
);

const text = computed<{ title: string; sub: string }>(() => {
  const s = state.value;
  switch (s?.phase) {
    case "countdown":
      return { title: t("startsIn", { n: s.seconds }), sub: "" };
    case "starting":
      return { title: t("preparing"), sub: s.name };
    case "stopping":
      return { title: t("saving"), sub: s.name };
    case "saved":
      return { title: formatClock(s.duration_ms), sub: t("saved") };
    case "recording":
      return {
        title: formatClock(live.value?.elapsed_ms ?? 0),
        sub: silent.value ? t("micSilentShort") : paused.value ? t("onPause") : s.name || t("recordingNow"),
      };
    default:
      return { title: "", sub: "" };
  }
});

const send = (action: "toggle-record" | "toggle-pause") => void emitTo("main", "shortcut", action);

function drag(e: MouseEvent) {
  if (e.button === 0) void getCurrentWindow().startDragging();
}

let timer = 0;
let unlisten: UnlistenFn | undefined;

onMounted(async () => {
  unlisten = await listen<BarState>("bar-state", ({ payload }) => {
    if (payload.phase !== "recording") live.value = null;
    state.value = payload;
  });
  timer = window.setInterval(async () => {
    if (!recording.value) return;
    const s = await api.barStatus().catch(() => null);
    if (!s || !recording.value) return;
    live.value = s;
    level.value = s.paused ? 0 : Math.max(Math.min(1, (s.mic_peak ?? 0) * 1.6), level.value * 0.72);
  }, 120);
});

onBeforeUnmount(() => {
  clearInterval(timer);
  unlisten?.();
});
</script>

<template>
  <div class="bar-wrap">
    <div class="bar" :class="{ warn: silent }" :title="t('barTitle')" @mousedown="drag">
      <span v-if="recording" class="dot" :class="{ paused }" />
      <div class="bar-main">
        <b>{{ text.title }}</b>
        <small v-if="text.sub">{{ text.sub }}</small>
      </div>
      <div v-if="recording && live?.mic_peak != null" class="bar-level" aria-hidden="true">
        <i :style="{ transform: `scaleY(${level})` }" />
      </div>
      <template v-if="recording">
        <button class="bar-btn" :aria-label="t(paused ? 'resume' : 'pause')" :title="`${t(paused ? 'resume' : 'pause')} (Ctrl+Alt+P)`" @mousedown.stop @click="send('toggle-pause')">
          <svg v-if="paused" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4.5v15l12-7.5-12-7.5Z" /></svg>
          <svg v-else viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="4.5" width="4.2" height="15" rx="1.2" /><rect x="13.8" y="4.5" width="4.2" height="15" rx="1.2" /></svg>
        </button>
        <button class="bar-btn stop" :aria-label="t('stop')" :title="`${t('stop')} (Ctrl+Alt+R)`" @mousedown.stop @click="send('toggle-record')">
          <svg viewBox="0 0 24 24" fill="currentColor"><rect x="5.5" y="5.5" width="13" height="13" rx="2.6" /></svg>
        </button>
      </template>
      <button v-else-if="state?.phase === 'countdown'" class="bar-btn" :aria-label="t('cancel')" :title="t('cancel')" @mousedown.stop @click="send('toggle-record')">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M6 6l12 12M18 6 6 18" /></svg>
      </button>
    </div>
  </div>
</template>
