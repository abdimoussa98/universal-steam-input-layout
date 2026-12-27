// Clicks for the ticks and beeps a layout asks the controller to make. Pausing or hiding the page cancels what is
// still to come, so nothing plays late.
let context, enabled = false, last;
const playing = new Set();
export function cancelSound() {
  for (const oscillator of playing) oscillator.stop();
  playing.clear();
  last = undefined;
}
export function enableSound(on) {
  enabled = on;
  if (!on) return cancelSound();
  context ??= new AudioContext();
  context.resume().catch(() => {});
}
const pitch = {beep: 1040, haptic: 240};
export function tick(at, scale, kind) {
  if (!enabled || document.hidden || context?.state !== 'running') return;
  const now = context.currentTime;
  const time = Math.max(now, last && at >= last.at ? last.time + (at - last.at) * scale / 1000 : now);
  last = {at, time};
  const oscillator = context.createOscillator(), gain = context.createGain();
  oscillator.frequency.value = pitch[kind] ?? 720;
  gain.gain.setValueAtTime(0.025, time);
  gain.gain.exponentialRampToValueAtTime(0.001, time + 0.035);
  oscillator.connect(gain).connect(context.destination);
  playing.add(oscillator);
  oscillator.onended = () => playing.delete(oscillator);
  oscillator.start(time);
  oscillator.stop(time + 0.04);
}
document.addEventListener('visibilitychange', () => { if (document.hidden) cancelSound(); });
