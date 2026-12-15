import { mount } from 'svelte';
import App from './App.svelte';
import { loadLanguage } from './lib/i18n';
import { locale } from './lib/locale.svelte';
import { watchContrast } from './lib/theme';
import './app.css';

watchContrast();

const start = () => mount(App, { target: document.getElementById('app')! });
if (locale.code === 'fr') start();
else void loadLanguage(locale.code).finally(start);
