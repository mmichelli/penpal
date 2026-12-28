if ('speechSynthesis' in window) {
  const showReadAloud = () => document.body.classList.toggle('can-read-aloud', Boolean(deviceVoice()));
  showReadAloud();
  speechSynthesis.addEventListener('voiceschanged', showReadAloud);
  document.addEventListener('click', event => {
    const button = event.target.closest('[data-say]');
    if (!button) return;
    const speech = new SpeechSynthesisUtterance(button.dataset.say);
    speech.voice = deviceVoice();
    speech.lang = speech.voice.lang;
    speech.rate = 0.9;
    speechSynthesis.cancel();
    speechSynthesis.speak(speech);
  });
}

window.__bw_hooks = {
  // What somebody typed before Blood was ready.
  find: { mounted: box => { if (box.value) box.dispatchEvent(new Event('input', { bubbles: true })); } },
};
