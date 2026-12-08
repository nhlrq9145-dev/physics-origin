"use strict";

const { app, BrowserWindow, Menu, dialog, ipcMain } = require("electron");
const fs = require("fs");
const path = require("path");

const APP_NAME = "Physics Origin";
const APP_ID = "com.physicsorigin.studio";
const isSmokeTest = process.argv.includes("--smoke-test");

app.setName(APP_NAME);
if (process.platform === "win32") {
  app.setAppUserModelId(APP_ID);
}

let mainWindow = null;
let currentLang = "zh-CN";

function getIconPath() {
  const icoPath = path.join(__dirname, "..", "..", "assets", "icon.ico");
  if (fs.existsSync(icoPath)) return icoPath;
  return path.join(__dirname, "..", "..", "assets", "icon.png");
}

function createMainWindow() {
  Menu.setApplicationMenu(null);

  const win = new BrowserWindow({
    title: APP_NAME,
    width: 1480,
    height: 920,
    minWidth: 1160,
    minHeight: 720,
    show: false,
    backgroundColor: "#090c12",
    icon: getIconPath(),
    titleBarStyle: "hidden",
    titleBarOverlay: {
      color: "#10151f",
      symbolColor: "#eef2f8",
      height: 39,
    },
    webPreferences: {
      preload: path.join(__dirname, "preload.js"),
      contextIsolation: true,
      nodeIntegration: false,
      spellcheck: false,
      devTools: !app.isPackaged || isSmokeTest,
    },
  });

  mainWindow = win;

  // Block any accidental external navigation so the studio stays 100% self-contained
  win.webContents.setWindowOpenHandler(() => ({ action: "deny" }));
  win.webContents.on("will-navigate", (event, url) => {
    if (!url.startsWith("file://")) {
      event.preventDefault();
    }
  });

  const rendererErrors = [];
  win.webContents.on("console-message", (_event, level, message, line, sourceId) => {
    if (level >= 3) {
      rendererErrors.push(`${message} (${sourceId}:${line})`);
    }
  });

  win.once("ready-to-show", () => {
    if (!isSmokeTest) {
      win.show();
    }
  });

  win.loadFile(path.join(__dirname, "..", "renderer", "window.html"));

  if (isSmokeTest) {
    win.webContents.once("did-finish-load", async () => {
      try {
        await new Promise((r) => setTimeout(r, 380));
        const langArg = process.argv.find((a) => a.startsWith("--lang="));
        const tplArg = process.argv.find((a) => a.startsWith("--template="));
        const openSettings = process.argv.includes("--open-settings");

        if (tplArg) {
          const tplKey = tplArg.slice("--template=".length);
          await win.webContents.executeJavaScript(
            `window.Physika && window.Physika.app && window.Physika.app.loadTemplate(${JSON.stringify(tplKey)})`
          );
        }
        if (langArg) {
          const targetLang = langArg.slice("--lang=".length);
          await win.webContents.executeJavaScript(
            `window.Physika && window.Physika.app && window.Physika.app.setLanguage(${JSON.stringify(targetLang)})`
          );
        }
        if (openSettings) {
          await win.webContents.executeJavaScript(
            `window.Physika && window.Physika.app && window.Physika.app.openSettingsModal()`
          );
        }
        await new Promise((r) => setTimeout(r, 260));

        const diag = await win.webContents.executeJavaScript(`({
          title: document.title,
          lang: window.Physika && window.Physika.I18n ? window.Physika.I18n.lang : "unknown",
          isDesktop: document.documentElement.classList.contains("is-desktop"),
          hasApp: !!(window.Physika && window.Physika.app),
          topbarHeight: document.getElementById("topbar") ? document.getElementById("topbar").getBoundingClientRect().height : 0,
          settingsOpen: document.getElementById("settings-modal") ? !document.getElementById("settings-modal").classList.contains("hidden") : false,
          templateCount: Object.keys((window.Physika && window.Physika.Templates) || {}).length,
          bodyCount: (window.Physika && window.Physika.app && window.Physika.app.world.bodies.length) || 0
        })`);
        if (rendererErrors.length > 0 || !diag.hasApp || !diag.isDesktop || diag.templateCount < 48 || diag.topbarHeight > 44) {
          console.error("SMOKE_FAIL", { diag, rendererErrors });
          app.exit(1);
          return;
        }
        const capArg = process.argv.find((a) => a.startsWith("--capture="));
        if (capArg) {
          const outPng = capArg.slice("--capture=".length);
          // Force fresh compositor rasterization on hidden window before capturePage
          const [w, h] = win.getSize();
          win.setSize(w, h + 1);
          await new Promise((r) => setTimeout(r, 180));
          const image = await win.webContents.capturePage();
          await fs.promises.writeFile(outPng, image.toPNG());
        }
        console.log("PHYSICS_ORIGIN_SMOKE_OK", JSON.stringify(diag));
        app.exit(0);
      } catch (err) {
        console.error("SMOKE_EXCEPTION", err);
        app.exit(1);
      }
    });
  }

  win.on("closed", () => {
    if (mainWindow === win) mainWindow = null;
  });
}

// Native File Save / Open / PNG Snapshot & Theme/Language IPC
ipcMain.on("desktop:set-lang", (_event, lang) => {
  currentLang = lang === "en-US" ? "en-US" : "zh-CN";
});

ipcMain.handle("desktop:save-project", async (_event, payload = {}) => {
  if (!mainWindow) return { ok: false };
  const en = currentLang === "en-US";
  try {
    let targetPath = payload.filePath || null;
    if (!targetPath) {
      const { canceled, filePath } = await dialog.showSaveDialog(mainWindow, {
        title: en ? "Save Physics Origin Project" : "保存 Physics Origin 仿真工程",
        defaultPath: payload.suggestedName || "project.phso",
        filters: [
          {
            name: en ? "Physics Origin Project (*.phso)" : "Physics Origin 工程文件 (*.phso)",
            extensions: ["phso"],
          },
          {
            name: en ? "JSON Model File (*.json)" : "JSON 模型文件 (*.json)",
            extensions: ["json"],
          },
        ],
      });
      if (canceled || !filePath) return { ok: false, canceled: true };
      targetPath = filePath;
    }
    await fs.promises.writeFile(targetPath, String(payload.content || ""), "utf8");
    return {
      ok: true,
      filePath: targetPath,
      fileName: path.basename(targetPath),
    };
  } catch (err) {
    return { ok: false, error: err.message };
  }
});

ipcMain.handle("desktop:open-project", async () => {
  if (!mainWindow) return { ok: false };
  const en = currentLang === "en-US";
  try {
    const { canceled, filePaths } = await dialog.showOpenDialog(mainWindow, {
      title: en ? "Open Physics Origin Project" : "打开 Physics Origin 仿真工程",
      properties: ["openFile"],
      filters: [
        {
          name: en ? "Physics Origin Projects (*.phso, *.json)" : "Physics Origin 工程 (*.phso, *.json)",
          extensions: ["phso", "json"],
        },
      ],
    });
    if (canceled || !filePaths || filePaths.length === 0) {
      return { ok: false, canceled: true };
    }
    const targetPath = filePaths[0];
    const content = await fs.promises.readFile(targetPath, "utf8");
    return {
      ok: true,
      filePath: targetPath,
      fileName: path.basename(targetPath),
      content,
    };
  } catch (err) {
    return { ok: false, error: err.message };
  }
});

ipcMain.handle("desktop:save-snapshot", async (_event, payload = {}) => {
  if (!mainWindow) return { ok: false };
  const en = currentLang === "en-US";
  try {
    const { canceled, filePath } = await dialog.showSaveDialog(mainWindow, {
      title: en ? "Save High-DPI Viewport Snapshot" : "保存高清仿真视口截图",
      defaultPath: payload.suggestedName || "Physics-Origin-Snapshot.png",
      filters: [
        {
          name: en ? "PNG High-DPI Image (*.png)" : "PNG 高清图像 (*.png)",
          extensions: ["png"],
        },
      ],
    });
    if (canceled || !filePath) return { ok: false, canceled: true };
    const rawBase64 = String(payload.dataUrl || "").replace(/^data:image\/png;base64,/, "");
    await fs.promises.writeFile(filePath, Buffer.from(rawBase64, "base64"));
    return {
      ok: true,
      filePath,
      fileName: path.basename(filePath),
    };
  } catch (err) {
    return { ok: false, error: err.message };
  }
});

ipcMain.on("desktop:set-theme", (_event, theme) => {
  if (!mainWindow || typeof mainWindow.setTitleBarOverlay !== "function") return;
  if (theme === "blueprint") {
    mainWindow.setTitleBarOverlay({
      color: "#fafcff",
      symbolColor: "#131c2b",
      height: 39,
    });
  } else {
    mainWindow.setTitleBarOverlay({
      color: "#10151f",
      symbolColor: "#eef2f8",
      height: 39,
    });
  }
});

ipcMain.on("desktop:set-title", (_event, title) => {
  if (mainWindow && typeof title === "string") {
    mainWindow.setTitle(title);
  }
});

const gotLock = isSmokeTest ? true : app.requestSingleInstanceLock();
if (!gotLock) {
  app.quit();
} else {
  if (!isSmokeTest) {
    app.on("second-instance", () => {
      if (mainWindow) {
        if (mainWindow.isMinimized()) mainWindow.restore();
        mainWindow.focus();
      }
    });
  }

  app.whenReady().then(createMainWindow);

  app.on("window-all-closed", () => {
    app.quit();
  });
}
