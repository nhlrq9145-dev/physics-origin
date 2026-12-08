"use strict";

const { contextBridge, ipcRenderer } = require("electron");

contextBridge.exposeInMainWorld("desktopAPI", {
  isDesktop: true,
  platform: process.platform,
  saveProject: (payload) => ipcRenderer.invoke("desktop:save-project", payload),
  openProject: () => ipcRenderer.invoke("desktop:open-project"),
  saveSnapshotPNG: (payload) => ipcRenderer.invoke("desktop:save-snapshot", payload),
  setTheme: (theme) => ipcRenderer.send("desktop:set-theme", theme),
  setLanguage: (lang) => ipcRenderer.send("desktop:set-lang", lang),
  setWindowTitle: (title) => ipcRenderer.send("desktop:set-title", title),
});
