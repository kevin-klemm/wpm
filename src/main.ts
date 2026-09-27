import './styles.css';
import { BundledContent } from './content';
import { systemClock } from './core/clock';
import { TestFactory } from './core/factory';
import { systemRandom } from './core/random';
import { WebStorageStore } from './storage/keyValueStore';
import { PersonalBestStore } from './storage/personalBests';
import { SettingsRepository } from './storage/settingsRepository';
import { animationFrameTicker, App, type Screens } from './ui/app';
import { ResultView } from './ui/resultView';
import { SettingsBar } from './ui/settingsBar';
import { StatusView } from './ui/statusView';
import { WordsView } from './ui/wordsView';

function required(id: string): HTMLElement {
  const node = document.getElementById(id);
  if (!node) throw new Error(`missing #${id}`);
  return node;
}

const testScreen = required('test');
const resultScreen = required('result');

const screens: Screens = {
  show(phase) {
    testScreen.hidden = phase !== 'test';
    resultScreen.hidden = phase !== 'result';
  },
  setTyping(typing) {
    document.body.classList.toggle('typing', typing);
  },
};

const store = new WebStorageStore(() => window.localStorage);

const app = new App({
  factory: new TestFactory(new BundledContent(), systemRandom, systemClock),
  settings: new SettingsRepository(store),
  bests: new PersonalBestStore(store),
  ticker: animationFrameTicker,
  screens,
  settingsBar: new SettingsBar(required('settings')),
  words: new WordsView(required('words')),
  status: new StatusView(required('status')),
  result: new ResultView(resultScreen),
});

app.mount(document);

// Moving the mouse brings the faded controls back mid-test.
document.addEventListener('mousemove', () => {
  document.body.classList.remove('typing');
});
