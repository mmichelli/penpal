// A voice. Only one on the device itself: the others send the words to a company.
function deviceVoice() {
  const voices = speechSynthesis.getVoices().filter(voice => voice.localService && voice.lang.startsWith('en'));
  return voices.find(voice => voice.lang.replace('_', '-') === 'en-GB') || voices[0];
}
