import { mount } from "svelte";
import "@fontsource/sora/400.css";
import "@fontsource/sora/600.css";
import "@fontsource/jetbrains-mono/400.css";
import "@fontsource/jetbrains-mono/600.css";
import "./app.css";
import App from "./App.svelte";

const target = document.getElementById("app");

if (target === null) {
  throw new Error("The page has no #app element.");
}

export default mount(App, { target });
