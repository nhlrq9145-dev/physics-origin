(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});
  const {
    Vec2,
    MATERIALS,
    PhysicsWorld,
    PinJoint,
    DistanceJoint,
    SpringJoint,
    PulleyJoint,
    PrismaticJoint,
    WeldJoint,
    GearJoint,
    Templates,
    ViewportRenderer,
    TelemetryOscilloscope,
  } = Physika;

  const L = (zh, en) => (Physika.I18n ? Physika.I18n.L(zh, en) : zh);

  const TOOL_PROMPTS = {
    select: {
      zh: "选择/变换 (V)：点击选中刚体、场区或约束 · 拖拽红/绿轴或旋转环变换 · 可直接拖拽速度/外力箭头端点",
      en: "Select / Transform (V): Click any body, field, optical source, or joint · Drag X/Y gizmo axes or rotation ring · Drag velocity/force arrow tips",
    },
    particle: {
      zh: "理想质点 (M)：点击放置无转动惯量质点 (I=0)，或按住向外拖拽同时赋予初速度 v₀（右侧可设电荷量 q）",
      en: "Ideal Particle (M): Click to place point mass (I=0), or drag outward to launch with initial velocity v₀ (set charge q in Inspector)",
    },
    box: {
      zh: "绘制矩形 (B)：拖拽创建光滑完全弹性矩形刚体 · 右侧可设为切割磁感线导体棒 · Shift 固定",
      en: "Box / Ramp (B): Drag to create ideal elastic box · Enable flux-cutting conducting rod in Inspector · Hold Shift for Static",
    },
    circle: {
      zh: "绘制圆体 (C)：从圆心拖拽设定半径 R · 右侧可切换实心柱(½mR²)或空心环(mR²) · Shift 固定",
      en: "Circle / Cylinder (C): Drag from center to set radius R · Switch Solid Cylinder (½mR²) or Hollow Hoop (mR²) · Shift for Static",
    },
    wedge: {
      zh: "劈块/多边形 (W)：拖拽创建光滑直角楔形劈 · 右侧可切换 3~8 正多边形 · Shift 固定",
      en: "Wedge / Polygon (W): Drag to create frictionless right wedge · Switch to 3–8 sided regular polygon in Inspector · Shift for Static",
    },
    arc: {
      zh: "光滑圆弧轨 (A)：从曲率中心拖拽创建半圆凹槽/圆环/凸球面 · Shift 固定",
      en: "Circular Arc Track (A): Drag from center of curvature to create semicircular bowl, vertical loop, or dome · Shift for Static",
    },
    conveyor: {
      zh: "传送带模型 (T)：从左滚轮拖拽至右滚轮创建任意倾角传送带 · 右侧可调带速 v、带加速度 a 与摩擦系数 μ",
      en: "Conveyor Belt (T): Drag from left roller to right roller at any angle · Adjust belt speed v, acceleration a, and friction μ in Inspector",
    },
    field: {
      zh: "有界电磁场区 (E)：框选创建有界匀强磁场(⊙/⊗ Bz)、匀强电场(E)、速度选择器正交场或回旋交变场",
      en: "Bounded EM Field Zone (E): Drag box for uniform magnetic (⊙/⊗ Bz), electric (E), crossed velocity-selector, or RF AC cyclotron gap",
    },
    optics: {
      zh: "几何光学光源 (O)：按住拖拽设定光束位置与发射方向 · 右侧可切换单束激光、平行光束、扇形光或白光七色色散束",
      en: "Optical Ray Source (O): Drag to position and aim beam · Choose White-Light Dispersion (7λ), Collimated Beam, Single Laser, or Fan",
    },
    velocity: {
      zh: "赋予初速度 (U)：在质点或刚体上按住拖拽设定初速度矢量 v₀ (m/s)，实时预演弹道",
      en: "Initial Velocity (U): Drag from any dynamic body to assign initial velocity vector v₀ (m/s) with live ballistic trajectory preview",
    },
    force: {
      zh: "施加外力/简谐激励 (F)：拖拽添加恒力、随体推力或正弦交变激励力 F₀·cos(2πft)",
      en: "External Force (F): Drag from application point on a dynamic body to apply constant, follower, or harmonic force F₀·cos(2πft)",
    },
    pin: {
      zh: "铰链/扭簧/电机 (J)：点击两物体重叠处铰接，或点击单物体铰接至空间",
      en: "Revolute Pin / Torsion Spring / Motor (J): Click overlap of two bodies to pin together, or single body to pin to world",
    },
    prismatic: {
      zh: "棱柱导轨副 (G)：在刚体上沿导轨方向拖拽，将其约束在无摩擦直线滑轨或销槽上",
      en: "Prismatic Slider Guide (G): Drag along desired rail axis on a dynamic body to constrain it to a frictionless linear guide",
    },
    weld: {
      zh: "刚性固接 (K)：点击两物体重叠处将其刚性焊接为复合体（右侧可设断裂阈值 Fmax）",
      en: "Rigid Weld (K): Click overlap of two bodies to weld into a compound body (optional fracture threshold Fmax in Inspector)",
    },
    spring: {
      zh: "理想胡克弹簧 (S)：连接两点创建无损弹簧 (默认阻尼 c=0)",
      en: "Ideal Hookean Spring (S): Drag between two points to connect a lossless harmonic spring (default damping c = 0)",
    },
    rod: {
      zh: "刚杆/柔索 (L)：连接两点创建无质量定长刚杆（右侧可切换为单向张力轻绳）",
      en: "Rigid Rod / Rope (L): Drag between two points for a massless rigid rod (switchable to unilateral slack-capable rope in Inspector)",
    },
    pulley: {
      zh: "滑轮/齿轮副 (P)：连接两自由配重创建定滑轮组；连接两铰接转子则自动创建啮合齿轮副",
      en: "Pulley / Gear Pair (P): Connect two free weights for an Atwood fixed pulley, or two pinned rotors for a meshing gear pair",
    },
  };

  function getToolPrompt(toolName) {
    const entry = TOOL_PROMPTS[toolName];
    if (!entry) return "";
    return Physika.I18n && Physika.I18n.isEn() ? entry.en : entry.zh;
  }

  class StudioApp {
    constructor() {
      this.world = new PhysicsWorld();
      this.canvas = document.getElementById("viewport-canvas");
      this.renderer = new ViewportRenderer(this.canvas);
      this.osc = new TelemetryOscilloscope(
        document.getElementById("osc-canvas"),
        document.getElementById("osc-readout"),
        document.getElementById("osc-legend")
      );

      this.playing = false;
      this.timeScale = 1.0;
      this.activeTool = "select";
      this.selection = null; // { kind: 'body' | 'constraint' | 'field', id }
      this.hoverBodyId = null;
      this.ghost = null;

      this.scrubIndex = null;
      this.dragAction = null;
      this.undoStack = [];
      this.toastTimer = null;
      this.currentProjectPath = null;
      this.lastFrameMs = performance.now();

      if (window.desktopAPI) {
        document.documentElement.classList.add("is-desktop");
      }

      this.cacheDom();
      this.applySettings(true);
      this.bindEvents();
      this.bindSettingsModal();
      this.renderer.resize();

      const defaultKey = this.elTemplateSelect.value || "prism_dispersion";
      this.loadTemplate(defaultKey, false);

      requestAnimationFrame((ts) => this.loop(ts));
    }

    loadTemplate(key, showNotice = false) {
      if (!Templates[key]) return;
      this.setPlaying(false);
      this.renderer.resetCamera();
      this.elTemplateSelect.value = key;
      const selId = Templates[key](this.world);
      if (Physika.I18n) {
        this.world.maxHistoryFrames = Physika.I18n.settings.maxHistoryFrames;
        this.world.maxTrailLength = Physika.I18n.settings.maxTrailLength;
        Physika.I18n.translateWorldEntities(this.world);
      }
      if (selId && this.world.getBodyById(selId)) {
        this.selection = { kind: "body", id: selId };
      } else if (selId && this.world.getRaySourceById(selId)) {
        this.selection = { kind: "ray", id: selId };
      } else if (selId && this.world.getFieldById(selId)) {
        this.selection = { kind: "field", id: selId };
      } else {
        this.selection = null;
      }
      this.currentProjectPath = null;
      if (window.desktopAPI?.setWindowTitle) {
        window.desktopAPI.setWindowTitle("Physics Origin");
      }
      this.elZoomReadout.textContent = `${L("比例", "Scale")} ${Math.round(this.renderer.ppm)} px/m`;
      this.syncWorldSettingsUI();
      this.rebuildInspector();
      this.refreshOutliner();
      this.updateTimelineUI();
      if (showNotice && this.elTemplateSelect.selectedOptions[0]) {
        this.showToast(
          `${L("已载入模型：", "Loaded model: ")}${this.elTemplateSelect.selectedOptions[0].text}`
        );
      }
    }

    cacheDom() {
      this.elTemplateSelect = document.getElementById("template-select");
      this.btnClear = document.getElementById("btn-clear-scene");
      this.btnUndo = document.getElementById("btn-undo");
      this.btnExport = document.getElementById("btn-export-json");
      this.btnImport = document.getElementById("btn-import-json");
      this.btnSnapshot = document.getElementById("btn-snapshot");

      this.elModeBadge = document.getElementById("mode-badge");
      this.elModeText = document.getElementById("mode-text");

      this.ovGrid = document.getElementById("ov-grid");
      this.ovSnap = document.getElementById("ov-snap");
      this.ovVel = document.getElementById("ov-vel");
      this.ovForce = document.getElementById("ov-force");
      this.ovCoM = document.getElementById("ov-com");
      this.ovTrails = document.getElementById("ov-trails");
      this.ovChart = document.getElementById("ov-chart");
      this.btnTheme = document.getElementById("btn-theme");
      this.btnSettings = document.getElementById("btn-settings");

      // Settings Modal DOM (unique preferences not duplicated on main UI)
      this.elSettingsModal = document.getElementById("settings-modal");
      this.btnCloseSettings = document.getElementById("btn-close-settings");
      this.btnResetSettings = document.getElementById("btn-reset-settings");
      this.btnDoneSettings = document.getElementById("btn-done-settings");
      this.selSetLang = document.getElementById("set-lang");
      this.selSetUiScale = document.getElementById("set-ui-scale");
      this.rngSetVelScale = document.getElementById("set-vel-scale");
      this.elValVelScale = document.getElementById("val-vel-scale");
      this.rngSetForceScale = document.getElementById("set-force-scale");
      this.elValForceScale = document.getElementById("val-force-scale");
      this.selSetTrailLen = document.getElementById("set-trail-len");
      this.selSetPrecision = document.getElementById("set-precision");
      this.selSetHistory = document.getElementById("set-history");

      this.toolBtns = Array.from(document.querySelectorAll(".tool-btn"));
      this.elToolPrompt = document.getElementById("tool-prompt");
      this.elCursorCoords = document.getElementById("cursor-coords");
      this.elZoomReadout = document.getElementById("zoom-readout");
      this.btnResetView = document.getElementById("btn-reset-view");
      this.elOscCard = document.getElementById("oscilloscope-card");
      this.oscTabs = Array.from(document.querySelectorAll(".osc-tab"));

      this.panelTabs = Array.from(document.querySelectorAll(".panel-tab"));
      this.elTabObject = document.getElementById("tab-object");
      this.elTabScene = document.getElementById("tab-scene");
      this.elInspectorEmpty = document.getElementById("inspector-empty");
      this.elInspectorContent = document.getElementById("inspector-content");
      this.elOutliner = document.getElementById("outliner-list");

      this.inWorldGx = document.getElementById("world-gx");
      this.inWorldGy = document.getElementById("world-gy");
      this.inWorldDrag = document.getElementById("world-drag");
      this.inWorldSubsteps = document.getElementById("world-substeps");
      this.inWorldOmega = document.getElementById("world-omega");
      this.inWorldNBody = document.getElementById("world-nbody");
      this.elNBodyGRow = document.getElementById("nbody-g-row");
      this.inWorldG = document.getElementById("world-G");
      this.inWorldCoulomb = document.getElementById("world-coulomb");
      this.elCoulombKRow = document.getElementById("coulomb-k-row");
      this.inWorldKCoulomb = document.getElementById("world-kcoulomb");
      this.inWorldEx = document.getElementById("world-ex");
      this.inWorldEy = document.getElementById("world-ey");
      this.inWorldBz = document.getElementById("world-bz");
      this.inWorldBuoyancy = document.getElementById("world-buoyancy");
      this.elBuoyancyRows = document.getElementById("buoyancy-rows");
      this.inWorldFluidY = document.getElementById("world-fluid-y");
      this.inWorldFluidRho = document.getElementById("world-fluid-rho");
      this.inWorldFluidDrag = document.getElementById("world-fluid-drag");
      this.inWorldLJ = document.getElementById("world-lj");
      this.elLJRows = document.getElementById("lj-rows");
      this.inWorldLJEps = document.getElementById("world-lj-eps");
      this.inWorldLJSigma = document.getElementById("world-lj-sigma");

      this.btnRewind = document.getElementById("btn-rewind");
      this.btnPlay = document.getElementById("btn-play");
      this.iconPlay = document.getElementById("icon-play");
      this.iconPause = document.getElementById("icon-pause");
      this.elPlayLabel = document.getElementById("play-label");
      this.btnStep = document.getElementById("btn-step");
      this.selSpeed = document.getElementById("sim-speed");

      this.elTimeCurrent = document.getElementById("time-current");
      this.elTimelineSlider = document.getElementById("timeline-slider");
      this.elTimeMax = document.getElementById("time-max");
      this.elStatConservation = document.getElementById("stat-conservation");
      this.elStatCounts = document.getElementById("stat-counts");
      this.elStatSolver = document.getElementById("stat-solver");
      this.elToast = document.getElementById("toast");
    }

    pushUndo() {
      if (this.playing) return;
      const snap = JSON.stringify(this.world.serializeScene());
      this.undoStack.push(snap);
      if (this.undoStack.length > 35) this.undoStack.shift();
    }

    undo() {
      if (this.playing) {
        this.rewindToEdit();
        return;
      }
      if (this.undoStack.length === 0) {
        this.showToast(L("没有可撤销的操作", "Nothing to undo"));
        return;
      }
      const snap = JSON.parse(this.undoStack.pop());
      this.world.loadSceneData(snap, true);
      Physika.I18n?.translateWorldEntities(this.world);
      this.selection = null;
      this.syncWorldSettingsUI();
      this.rebuildInspector();
      this.refreshOutliner();
      this.showToast(L("已撤销上一步修改", "Undid last edit"));
    }

    applyTheme(theme) {
      const t = theme === "blueprint" ? "blueprint" : "obsidian";
      this.renderer.theme = t;
      document.documentElement.setAttribute("data-theme", t);
      if (window.desktopAPI?.setTheme) {
        window.desktopAPI.setTheme(t);
      }
      if (Physika.I18n) {
        Physika.I18n.settings.theme = t;
        Physika.I18n.save();
      }
    }

    setLanguage(lang, showNotice = false) {
      if (!Physika.I18n) return;
      const normalized = lang === "en-US" ? "en-US" : "zh-CN";
      Physika.I18n.settings.lang = normalized;
      Physika.I18n.save();
      if (this.selSetLang) this.selSetLang.value = normalized;
      if (window.desktopAPI?.setLanguage) {
        window.desktopAPI.setLanguage(normalized);
      }

      Physika.I18n.applyStaticDOM();
      Physika.I18n.translateWorldEntities(this.world);
      if (!this.playing && this.world.time === 0 && this.world.bodies.length > 0) {
        this.world.authoredSnapshot = this.world.serializeScene();
      }
      this.osc.setMode(this.osc.mode);
      this.setTool(this.activeTool);
      this.elPlayLabel.textContent = this.playing
        ? L("暂停仿真", "Pause")
        : L("运行仿真", "Simulate");
      this.elZoomReadout.textContent = `${L("比例", "Scale")} ${Math.round(this.renderer.ppm)} px/m`;
      this.updateModeBadge();
      this.rebuildInspector();
      this.refreshOutliner();
      this.updateTimelineUI();

      if (showNotice) {
        this.showToast(
          L("界面语言已切换为简体中文", "Interface language switched to English")
        );
      }
    }

    applySettings(applyOverlays = false) {
      if (!Physika.I18n) return;
      const s = Physika.I18n.settings;
      this.applyTheme(s.theme);
      this.renderer.velScale = Number(s.velScale) || 0.22;
      this.renderer.forceScale = Number(s.forceScale) || 0.045;
      this.world.maxHistoryFrames = Number(s.maxHistoryFrames) || 1800;
      this.world.maxTrailLength = Number(s.maxTrailLength) || 320;

      if (applyOverlays) {
        this.renderer.showGrid = !!s.showGrid;
        this.renderer.snapToGrid = !!s.snapToGrid;
        this.renderer.showVelocity = !!s.showVelocity;
        this.renderer.showForces = !!s.showForces;
        this.renderer.showTrails = !!s.showTrails;
        this.ovGrid.classList.toggle("active", this.renderer.showGrid);
        this.ovSnap.classList.toggle("active", this.renderer.snapToGrid);
        this.ovVel.classList.toggle("active", this.renderer.showVelocity);
        this.ovForce.classList.toggle("active", this.renderer.showForces);
        this.ovTrails.classList.toggle("active", this.renderer.showTrails);
        this.elOscCard.classList.toggle("hidden", !s.showOscilloscope);
        this.ovChart.classList.toggle("active", !!s.showOscilloscope);
      }

      this.setLanguage(s.lang, false);
    }

    syncSettingsModalUI() {
      if (!Physika.I18n || !this.elSettingsModal) return;
      const s = Physika.I18n.settings;
      this.selSetLang.value = s.lang;
      this.selSetUiScale.value = s.uiScale;
      this.rngSetVelScale.value = String(s.velScale);
      this.elValVelScale.textContent = Number(s.velScale).toFixed(2);
      this.rngSetForceScale.value = String(s.forceScale);
      this.elValForceScale.textContent = Number(s.forceScale).toFixed(3);
      this.selSetTrailLen.value = String(s.maxTrailLength);
      this.selSetPrecision.value = String(s.precision);
      this.selSetHistory.value = String(s.maxHistoryFrames);
    }

    openSettingsModal() {
      if (!this.elSettingsModal) return;
      this.syncSettingsModalUI();
      this.elSettingsModal.classList.remove("hidden");
    }

    closeSettingsModal() {
      if (!this.elSettingsModal) return;
      this.elSettingsModal.classList.add("hidden");
    }

    bindSettingsModal() {
      if (!this.elSettingsModal || !Physika.I18n) return;
      const s = () => Physika.I18n.settings;
      const save = () => Physika.I18n.save();

      this.btnSettings?.addEventListener("click", () => this.openSettingsModal());
      this.btnCloseSettings?.addEventListener("click", () => this.closeSettingsModal());
      this.btnDoneSettings?.addEventListener("click", () => this.closeSettingsModal());
      this.elSettingsModal.addEventListener("pointerdown", (e) => {
        if (e.target === this.elSettingsModal) this.closeSettingsModal();
      });

      this.selSetLang.addEventListener("change", () => {
        this.setLanguage(this.selSetLang.value, true);
      });

      this.selSetUiScale.addEventListener("change", () => {
        s().uiScale = this.selSetUiScale.value;
        save();
        Physika.I18n.applyStaticDOM();
        this.renderer.resize();
      });

      this.rngSetVelScale.addEventListener("input", () => {
        const val = parseFloat(this.rngSetVelScale.value) || 0.22;
        s().velScale = val;
        this.renderer.velScale = val;
        this.elValVelScale.textContent = val.toFixed(2);
        save();
      });

      this.rngSetForceScale.addEventListener("input", () => {
        const val = parseFloat(this.rngSetForceScale.value) || 0.045;
        s().forceScale = val;
        this.renderer.forceScale = val;
        this.elValForceScale.textContent = val.toFixed(3);
        save();
      });

      this.selSetTrailLen.addEventListener("change", () => {
        const val = parseInt(this.selSetTrailLen.value, 10) || 320;
        s().maxTrailLength = val;
        this.world.maxTrailLength = val;
        for (const b of this.world.bodies) {
          while (b.trail && b.trail.length > val) b.trail.shift();
        }
        save();
      });

      this.selSetPrecision.addEventListener("change", () => {
        s().precision = parseInt(this.selSetPrecision.value, 10) || 3;
        save();
        this.updateLiveTelemetryDOM();
        this.updateTimelineUI();
      });

      this.selSetHistory.addEventListener("change", () => {
        const val = parseInt(this.selSetHistory.value, 10) || 1800;
        s().maxHistoryFrames = val;
        this.world.maxHistoryFrames = val;
        while (this.world.history.length > val) {
          this.world.history.shift();
        }
        this.updateTimelineUI();
        save();
      });

      this.btnResetSettings.addEventListener("click", () => {
        Physika.I18n.resetDefaults();
        this.applySettings(true);
        this.renderer.resize();
        this.syncWorldSettingsUI();
        this.syncSettingsModalUI();
        this.showToast(
          L("已恢复全部默认设置", "All preferences restored to defaults")
        );
      });
    }

    commitEditChange() {
      if (!this.playing && this.world.time === 0) {
        this.world.captureAuthoredState();
      }
      this.refreshOutliner();
      this.updateTimelineUI();
    }

    bindEvents() {
      window.addEventListener("resize", () => this.renderer.resize());

      this.elTemplateSelect.addEventListener("change", () => {
        const key = this.elTemplateSelect.value;
        this.loadTemplate(key, true);
      });

      this.btnClear.addEventListener("click", () => {
        this.pushUndo();
        this.setPlaying(false);
        Templates.empty(this.world);
        if (Physika.I18n) {
          this.world.maxHistoryFrames = Physika.I18n.settings.maxHistoryFrames || 1800;
          this.world.maxTrailLength = Physika.I18n.settings.maxTrailLength || 320;
          Physika.I18n.translateWorldEntities(this.world);
        }
        this.elTemplateSelect.value = "empty";
        this.currentProjectPath = null;
        if (window.desktopAPI?.setWindowTitle) {
          window.desktopAPI.setWindowTitle(
            L("Physics Origin — 未命名工程", "Physics Origin — Untitled Project")
          );
        }
        this.selection = null;
        this.syncWorldSettingsUI();
        this.rebuildInspector();
        this.refreshOutliner();
        this.updateTimelineUI();
        this.showToast(L("已创建空白理想工程台", "Created blank ideal workbench"));
      });

      this.btnUndo.addEventListener("click", () => this.undo());

      this.btnExport.addEventListener("click", (e) => {
        this.saveProjectFile(e.shiftKey);
      });

      this.btnImport.addEventListener("click", () => {
        this.openProjectFile();
      });

      if (this.btnSnapshot) {
        this.btnSnapshot.addEventListener("click", () => {
          this.saveViewportSnapshot();
        });
      }

      const bindToggle = (btn, prop, persistKey, msgOnFn, msgOffFn) => {
        btn.addEventListener("click", () => {
          this.renderer[prop] = !this.renderer[prop];
          btn.classList.toggle("active", this.renderer[prop]);
          if (persistKey && Physika.I18n) {
            Physika.I18n.settings[persistKey] = this.renderer[prop];
            Physika.I18n.save();
          }
          if (msgOnFn) this.showToast(this.renderer[prop] ? msgOnFn() : msgOffFn());
        });
      };
      bindToggle(this.ovGrid, "showGrid", "showGrid");
      bindToggle(this.ovSnap, "snapToGrid", "snapToGrid");
      bindToggle(this.ovVel, "showVelocity", "showVelocity");
      bindToggle(this.ovForce, "showForces", "showForces");
      bindToggle(
        this.ovCoM,
        "showCoM",
        null,
        () => L("已开启质心参考系跟随与质心速度 v' 显示", "Enabled Center-of-Mass Frame Follow & v' Vectors"),
        () => L("已切回实验室惯性参考系", "Switched back to Lab Inertial Frame")
      );
      bindToggle(this.ovTrails, "showTrails", "showTrails");

      this.ovChart.addEventListener("click", () => {
        const hidden = this.elOscCard.classList.toggle("hidden");
        this.ovChart.classList.toggle("active", !hidden);
        if (Physika.I18n) {
          Physika.I18n.settings.showOscilloscope = !hidden;
          Physika.I18n.save();
        }
      });

      this.btnTheme.addEventListener("click", () => {
        const next = this.renderer.theme === "obsidian" ? "blueprint" : "obsidian";
        this.applyTheme(next);
      });

      for (const btn of this.toolBtns) {
        btn.addEventListener("click", () => {
          this.setTool(btn.getAttribute("data-tool"));
        });
      }

      for (const t of this.oscTabs) {
        t.addEventListener("click", () => {
          for (const x of this.oscTabs) x.classList.toggle("active", x === t);
          this.osc.setMode(t.getAttribute("data-mode"));
        });
      }

      this.btnResetView.addEventListener("click", () => {
        this.renderer.resetCamera();
        this.elZoomReadout.textContent = `${L("比例", "Scale")} ${Math.round(this.renderer.ppm)} px/m`;
      });

      for (const pt of this.panelTabs) {
        pt.addEventListener("click", () => {
          const tab = pt.getAttribute("data-tab");
          for (const x of this.panelTabs) x.classList.toggle("active", x === pt);
          this.elTabObject.classList.toggle("hidden", tab !== "object");
          this.elTabScene.classList.toggle("hidden", tab !== "scene");
          if (tab === "scene") this.refreshOutliner();
        });
      }

      const applyWorldEnv = () => {
        if (this.playing) this.rewindToEdit();
        this.world.gravity.x = parseFloat(this.inWorldGx.value) || 0;
        this.world.gravity.y = parseFloat(this.inWorldGy.value) || 0;
        this.world.linearDrag = Math.max(0, parseFloat(this.inWorldDrag.value) || 0);
        this.world.substeps = parseInt(this.inWorldSubsteps.value, 10) || 60;
        this.world.frameOmega = parseFloat(this.inWorldOmega.value) || 0;
        this.world.nBodyGravity = this.inWorldNBody.checked;
        this.world.G = Math.max(0.1, parseFloat(this.inWorldG.value) || 8.0);
        this.world.coulombEnabled = this.inWorldCoulomb.checked;
        this.world.kCoulomb = Math.max(0.1, parseFloat(this.inWorldKCoulomb.value) || 20.0);
        this.world.electricField.x = parseFloat(this.inWorldEx.value) || 0;
        this.world.electricField.y = parseFloat(this.inWorldEy.value) || 0;
        this.world.magneticBz = parseFloat(this.inWorldBz.value) || 0;
        this.world.buoyancyEnabled = this.inWorldBuoyancy.checked;
        this.world.fluidLevelY = parseFloat(this.inWorldFluidY.value) || 1.8;
        this.world.fluidDensity = Math.max(0.1, parseFloat(this.inWorldFluidRho.value) || 14.0);
        this.world.fluidDrag = Math.max(0, parseFloat(this.inWorldFluidDrag.value) || 0);
        if (this.inWorldLJ) {
          this.world.ljEnabled = this.inWorldLJ.checked;
          this.world.ljEpsilon = Math.max(0.05, parseFloat(this.inWorldLJEps.value) || 1.6);
          this.world.ljSigma = Math.max(0.15, parseFloat(this.inWorldLJSigma.value) || 0.44);
          this.elLJRows.classList.toggle("hidden", !this.world.ljEnabled);
        }

        this.elNBodyGRow.classList.toggle("hidden", !this.world.nBodyGravity);
        this.elCoulombKRow.classList.toggle("hidden", !this.world.coulombEnabled);
        this.elBuoyancyRows.classList.toggle("hidden", !this.world.buoyancyEnabled);
        this.elStatSolver.textContent = `${this.world.substeps * 60} Hz RATTLE`;
        this.commitEditChange();
      };

      for (const el of [
        this.inWorldGx,
        this.inWorldGy,
        this.inWorldDrag,
        this.inWorldSubsteps,
        this.inWorldOmega,
        this.inWorldNBody,
        this.inWorldG,
        this.inWorldCoulomb,
        this.inWorldKCoulomb,
        this.inWorldEx,
        this.inWorldEy,
        this.inWorldBz,
        this.inWorldBuoyancy,
        this.inWorldFluidY,
        this.inWorldFluidRho,
        this.inWorldFluidDrag,
        this.inWorldLJ,
        this.inWorldLJEps,
        this.inWorldLJSigma,
      ]) {
        if (el) el.addEventListener("change", applyWorldEnv);
      }

      document.querySelectorAll("[data-grav]").forEach((chip) => {
        chip.addEventListener("click", () => {
          const [gx, gy] = chip.getAttribute("data-grav").split(",").map(Number);
          this.inWorldGx.value = gx.toFixed(2);
          this.inWorldGy.value = gy.toFixed(2);
          applyWorldEnv();
        });
      });

      this.btnPlay.addEventListener("click", () => this.setPlaying(!this.playing));
      this.btnRewind.addEventListener("click", () => this.rewindToEdit());
      this.btnStep.addEventListener("click", () => {
        if (this.playing) this.setPlaying(false);
        if (this.world.time === 0) this.world.captureAuthoredState();
        this.scrubIndex = null;
        this.world.step(1 / 60);
        this.updateModeBadge();
        this.updateTimelineUI();
        this.updateLiveTelemetryDOM();
      });

      this.selSpeed.addEventListener("change", () => {
        this.timeScale = parseFloat(this.selSpeed.value) || 1.0;
      });

      this.elTimelineSlider.addEventListener("input", () => {
        if (this.playing) this.setPlaying(false);
        const idx = parseInt(this.elTimelineSlider.value, 10) || 0;
        this.scrubIndex = idx;
        this.world.scrubToHistoryIndex(idx);
        this.elTimeCurrent.textContent = `t = ${this.world.time.toFixed(3)} s`;
        this.rebuildInspector();
      });

      this.bindViewportPointer();

      // Enter in any inspector numeric/text field commits immediately (blur -> change)
      this.elInspectorContent.addEventListener("keydown", (e) => {
        if (e.key === "Enter" && e.target?.tagName === "INPUT") {
          e.preventDefault();
          e.target.blur();
        }
      });

      window.addEventListener("keydown", (e) => {
        if ((e.ctrlKey || e.metaKey) && e.key === ",") {
          e.preventDefault();
          if (this.elSettingsModal && !this.elSettingsModal.classList.contains("hidden")) {
            this.closeSettingsModal();
          } else {
            this.openSettingsModal();
          }
          return;
        }
        if (
          e.key === "Escape" &&
          this.elSettingsModal &&
          !this.elSettingsModal.classList.contains("hidden")
        ) {
          e.preventDefault();
          this.closeSettingsModal();
          return;
        }

        const tag = e.target?.tagName;
        if (tag === "INPUT" || tag === "SELECT" || tag === "TEXTAREA") return;

        if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
          e.preventDefault();
          this.saveProjectFile(e.shiftKey);
          return;
        }
        if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "o") {
          e.preventDefault();
          this.openProjectFile();
          return;
        }
        if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "n") {
          e.preventDefault();
          this.btnClear.click();
          return;
        }
        if (e.key === "F12") {
          e.preventDefault();
          this.saveViewportSnapshot();
          return;
        }
        if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z") {
          e.preventDefault();
          this.undo();
          return;
        }
        if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "d") {
          e.preventDefault();
          this.duplicateSelected();
          return;
        }

        const k = e.key.toLowerCase();
        if (e.code === "Space") {
          e.preventDefault();
          this.setPlaying(!this.playing);
        } else if (e.key === "Delete" || e.key === "Backspace" || k === "x") {
          this.deleteSelected();
        } else if (k === "v" || e.key === "Escape") {
          this.setTool("select");
        } else if (k === "m") {
          this.setTool("particle");
        } else if (k === "b") {
          this.setTool("box");
        } else if (k === "c") {
          this.setTool("circle");
        } else if (k === "w") {
          this.setTool("wedge");
        } else if (k === "a") {
          this.setTool("arc");
        } else if (k === "t") {
          this.setTool("conveyor");
        } else if (k === "e") {
          this.setTool("field");
        } else if (k === "o") {
          this.setTool("optics");
        } else if (k === "u") {
          this.setTool("velocity");
        } else if (k === "f") {
          this.setTool("force");
        } else if (k === "j") {
          this.setTool("pin");
        } else if (k === "g") {
          this.setTool("prismatic");
        } else if (k === "k") {
          this.setTool("weld");
        } else if (k === "s") {
          this.setTool("spring");
        } else if (k === "l") {
          this.setTool("rod");
        } else if (k === "p") {
          this.setTool("pulley");
        } else if (k === "r" && e.shiftKey) {
          this.rewindToEdit();
        } else if (e.key === ".") {
          this.btnStep.click();
        } else if (e.key === "Home") {
          this.btnResetView.click();
        }
      });
    }

    setTool(toolName) {
      this.activeTool = toolName;
      for (const b of this.toolBtns) {
        b.classList.toggle("active", b.getAttribute("data-tool") === toolName);
      }
      this.elToolPrompt.textContent = getToolPrompt(toolName);
      this.canvas.style.cursor = toolName === "select" ? "default" : "crosshair";
    }

    setPlaying(play) {
      if (play && !this.playing) {
        this.scrubIndex = null;
        if (this.world.time === 0) {
          this.world.captureAuthoredState();
        }
        this.playing = true;
      } else {
        this.playing = false;
      }

      this.btnPlay.classList.toggle("running", this.playing);
      this.iconPlay.classList.toggle("hidden", this.playing);
      this.iconPause.classList.toggle("hidden", !this.playing);
      this.elPlayLabel.textContent = this.playing
        ? L("暂停仿真", "Pause")
        : L("运行仿真", "Simulate");
      this.updateModeBadge();
      this.rebuildInspector();
    }

    rewindToEdit() {
      this.playing = false;
      this.scrubIndex = null;
      this.btnPlay.classList.remove("running");
      this.iconPlay.classList.remove("hidden");
      this.iconPause.classList.add("hidden");
      this.elPlayLabel.textContent = L("运行仿真", "Simulate");

      this.world.restoreAuthoredState();
      Physika.I18n?.translateWorldEntities(this.world);
      if (this.selection) {
        const exists =
          this.selection.kind === "body"
            ? this.world.getBodyById(this.selection.id)
            : this.selection.kind === "field"
            ? this.world.getFieldById(this.selection.id)
            : this.selection.kind === "ray"
            ? this.world.getRaySourceById(this.selection.id)
            : this.world.getConstraintById(this.selection.id);
        if (!exists) this.selection = null;
      }
      this.updateModeBadge();
      this.rebuildInspector();
      this.updateTimelineUI();
      this.showToast(L("已回到初始搭建状态 (t = 0.000 s)", "Rewound to authoring state (t = 0.000 s)"));
    }

    updateModeBadge() {
      const isEdit = !this.playing && this.world.time === 0;
      this.elModeBadge.classList.toggle("edit", isEdit);
      this.elModeBadge.classList.toggle("sim", !isEdit);
      this.elModeText.textContent = this.playing
        ? L("物理仿真中 · SIMULATING", "SIMULATING")
        : isEdit
        ? L("搭建编辑态 · EDIT", "EDIT MODE (t = 0)")
        : L("仿真已暂停 · PAUSED", "PAUSED");
    }

    syncWorldSettingsUI() {
      this.inWorldGx.value = this.world.gravity.x.toFixed(2);
      this.inWorldGy.value = this.world.gravity.y.toFixed(2);
      this.inWorldDrag.value = this.world.linearDrag.toFixed(2);
      this.inWorldSubsteps.value = String(this.world.substeps);
      this.inWorldOmega.value = this.world.frameOmega.toFixed(2);
      this.inWorldNBody.checked = this.world.nBodyGravity;
      this.elNBodyGRow.classList.toggle("hidden", !this.world.nBodyGravity);
      this.inWorldG.value = this.world.G.toFixed(1);
      this.inWorldCoulomb.checked = this.world.coulombEnabled;
      this.elCoulombKRow.classList.toggle("hidden", !this.world.coulombEnabled);
      this.inWorldKCoulomb.value = this.world.kCoulomb.toFixed(1);
      this.inWorldEx.value = this.world.electricField.x.toFixed(1);
      this.inWorldEy.value = this.world.electricField.y.toFixed(1);
      this.inWorldBz.value = this.world.magneticBz.toFixed(2);
      this.inWorldBuoyancy.checked = this.world.buoyancyEnabled;
      this.elBuoyancyRows.classList.toggle("hidden", !this.world.buoyancyEnabled);
      this.inWorldFluidY.value = this.world.fluidLevelY.toFixed(2);
      this.inWorldFluidRho.value = this.world.fluidDensity.toFixed(1);
      this.inWorldFluidDrag.value = this.world.fluidDrag.toFixed(2);
      if (this.inWorldLJ) {
        this.inWorldLJ.checked = this.world.ljEnabled;
        this.elLJRows.classList.toggle("hidden", !this.world.ljEnabled);
        this.inWorldLJEps.value = this.world.ljEpsilon.toFixed(2);
        this.inWorldLJSigma.value = this.world.ljSigma.toFixed(2);
      }
      this.elStatSolver.textContent = `${this.world.substeps * 60} Hz RATTLE`;
    }

    /* ==================== HIT TESTING & VIEWPORT INTERACTION ==================== */

    hitTestBodies(wx, wy) {
      for (let pass = 0; pass < 2; pass++) {
        for (let i = this.world.bodies.length - 1; i >= 0; i--) {
          const b = this.world.bodies[i];
          if (pass === 0 && b.type === "static") continue;
          if (pass === 1 && b.type !== "static") continue;
          if (b.containsPoint(wx, wy, 5 / this.renderer.ppm)) {
            return b;
          }
        }
      }
      return null;
    }

    hitTestFields(wx, wy) {
      for (let i = this.world.fields.length - 1; i >= 0; i--) {
        if (this.world.fields[i].containsPoint(wx, wy)) {
          return this.world.fields[i];
        }
      }
      return null;
    }

    hitTestRaySources(wx, wy) {
      const pad = 10 / this.renderer.ppm;
      for (let i = this.world.raySources.length - 1; i >= 0; i--) {
        if (this.world.raySources[i].containsPoint(wx, wy, pad)) {
          return this.world.raySources[i];
        }
      }
      return null;
    }

    hitTestConstraints(sx, sy) {
      const thresh = 11;
      for (let i = this.world.constraints.length - 1; i >= 0; i--) {
        const c = this.world.constraints[i];
        const anchors = c.getWorldAnchors(this.world);
        if (c.kind === "pin" || c.kind === "weld") {
          const sp = this.renderer.worldToScreen(anchors.pA.x, anchors.pA.y);
          if (Math.hypot(sx - sp.x, sy - sp.y) < thresh + 3) return c;
        } else if (c.kind === "spring" || c.kind === "rod" || c.kind === "gear") {
          const sA = this.renderer.worldToScreen(anchors.pA.x, anchors.pA.y);
          const sB = this.renderer.worldToScreen(anchors.pB.x, anchors.pB.y);
          if (this.pointToSegmentDist(sx, sy, sA.x, sA.y, sB.x, sB.y) < thresh) {
            return c;
          }
        } else if (c.kind === "prismatic") {
          const sB = this.renderer.worldToScreen(anchors.pB.x, anchors.pB.y);
          if (Math.hypot(sx - sB.x, sy - sB.y) < 14) return c;
        } else if (c.kind === "pulley") {
          const sPA = this.renderer.worldToScreen(anchors.pA.x, anchors.pA.y);
          const sPB = this.renderer.worldToScreen(anchors.pB.x, anchors.pB.y);
          const sSA = this.renderer.worldToScreen(anchors.sA.x, anchors.sA.y);
          const sSB = this.renderer.worldToScreen(anchors.sB.x, anchors.sB.y);
          if (
            this.pointToSegmentDist(sx, sy, sPA.x, sPA.y, sSA.x, sSA.y) < thresh ||
            this.pointToSegmentDist(sx, sy, sSA.x, sSA.y, sSB.x, sSB.y) < thresh ||
            this.pointToSegmentDist(sx, sy, sSB.x, sSB.y, sPB.x, sPB.y) < thresh
          ) {
            return c;
          }
        }
      }
      return null;
    }

    pointToSegmentDist(px, py, x1, y1, x2, y2) {
      const dx = x2 - x1;
      const dy = y2 - y1;
      const l2 = dx * dx + dy * dy;
      if (l2 < 1e-4) return Math.hypot(px - x1, py - y1);
      const t = Vec2.clamp(((px - x1) * dx + (py - y1) * dy) / l2, 0, 1);
      return Math.hypot(px - (x1 + t * dx), py - (y1 + t * dy));
    }

    hitTestVectorHandles(sx, sy) {
      if (this.playing) return null;

      if (this.renderer.showVelocity) {
        for (const b of this.world.bodies) {
          if (b.type === "static" || Math.hypot(b.vx, b.vy) < 0.02) continue;
          const tip = this.renderer.worldToScreen(
            b.x + b.vx * this.renderer.velScale,
            b.y + b.vy * this.renderer.velScale
          );
          if (Math.hypot(sx - tip.x, sy - tip.y) < 11) {
            return { type: "vel-tip", body: b };
          }
        }
      }

      if (this.renderer.showForces) {
        for (const b of this.world.bodies) {
          for (const f of b.forces) {
            if (!f.enabled) continue;
            const wp = b.localToWorld(f.localAnchor);
            const wf = b.getWorldForceVector(f, 0);
            const tip = this.renderer.worldToScreen(
              wp.x + wf.x * this.renderer.forceScale,
              wp.y + wf.y * this.renderer.forceScale
            );
            if (Math.hypot(sx - tip.x, sy - tip.y) < 11) {
              return { type: "force-tip", body: b, force: f };
            }
          }
        }
      }
      return null;
    }

    hitTestTransformGizmo(sx, sy, target) {
      const c = this.renderer.worldToScreen(target.x, target.y);
      if (target.shape !== "particle") {
        const bRad = target.boundRadius ?? Math.max(target.width || 1, target.height || 1) * 0.5;
        const rotRadius = Math.max(44, bRad * this.renderer.ppm + 18);
        const knobX = c.x + Math.cos(-target.angle) * rotRadius;
        const knobY = c.y + Math.sin(-target.angle) * rotRadius;
        if (Math.hypot(sx - knobX, sy - knobY) < 12) return "rotate";
      }
      if (Math.hypot(sx - c.x, sy - c.y) < 10) return "move-xy";
      if (this.pointToSegmentDist(sx, sy, c.x + 10, c.y, c.x + 58, c.y) < 9) return "move-x";
      if (this.pointToSegmentDist(sx, sy, c.x, c.y - 10, c.x, c.y - 58) < 9) return "move-y";
      return null;
    }

    bindViewportPointer() {
      this.canvas.addEventListener("contextmenu", (e) => e.preventDefault());

      this.canvas.addEventListener(
        "wheel",
        (e) => {
          e.preventDefault();
          const rect = this.canvas.getBoundingClientRect();
          const sx = e.clientX - rect.left;
          const sy = e.clientY - rect.top;
          const before = this.renderer.screenToWorld(sx, sy);

          const factor = e.deltaY > 0 ? 0.9 : 1.11;
          this.renderer.ppm = Vec2.clamp(this.renderer.ppm * factor, 14, 280);

          const after = this.renderer.screenToWorld(sx, sy);
          this.renderer.camX += before.x - after.x;
          this.renderer.camY += before.y - after.y;

          this.elZoomReadout.textContent = `${L("比例", "Scale")} ${Math.round(this.renderer.ppm)} px/m`;
        },
        { passive: false }
      );

      this.canvas.addEventListener("pointerdown", (e) => {
        const rect = this.canvas.getBoundingClientRect();
        const sx = e.clientX - rect.left;
        const sy = e.clientY - rect.top;
        const wRaw = this.renderer.screenToWorld(sx, sy);
        const wSnap = this.renderer.snapPoint(wRaw.x, wRaw.y, e.altKey);

        this.canvas.setPointerCapture(e.pointerId);

        if (e.button === 1 || e.button === 2) {
          this.dragAction = {
            kind: "pan",
            startSx: sx,
            startSy: sy,
            camX0: this.renderer.camX,
            camY0: this.renderer.camY,
          };
          return;
        }

        if (e.button !== 0) return;

        if (!this.playing && this.world.time > 0 && this.activeTool !== "select") {
          this.rewindToEdit();
        }

        if (this.activeTool === "select") {
          const vecHit = this.hitTestVectorHandles(sx, sy);
          if (vecHit) {
            this.pushUndo();
            this.selectObject("body", vecHit.body.id);
            this.dragAction = {
              kind: vecHit.type,
              body: vecHit.body,
              force: vecHit.force,
            };
            return;
          }

          if (!this.playing && this.selection) {
            const selTarget =
              this.selection.kind === "body"
                ? this.world.getBodyById(this.selection.id)
                : this.selection.kind === "field"
                ? this.world.getFieldById(this.selection.id)
                : this.selection.kind === "ray"
                ? this.world.getRaySourceById(this.selection.id)
                : null;
            if (selTarget) {
              const gizmoMode = this.hitTestTransformGizmo(sx, sy, selTarget);
              if (gizmoMode) {
                this.pushUndo();
                this.dragAction = {
                  kind: "gizmo",
                  mode: gizmoMode,
                  target: selTarget,
                  isField: this.selection.kind !== "body",
                  startW: wRaw,
                  origX: selTarget.x,
                  origY: selTarget.y,
                  origAngle: selTarget.angle,
                };
                return;
              }
            }
          }

          const hitRay = this.hitTestRaySources(wRaw.x, wRaw.y);
          if (hitRay) {
            this.selectObject("ray", hitRay.id);
            if (!this.playing) {
              this.pushUndo();
              this.dragAction = {
                kind: "gizmo",
                mode: "move-xy",
                target: hitRay,
                isField: true,
                startW: wRaw,
                origX: hitRay.x,
                origY: hitRay.y,
                origAngle: hitRay.angle,
              };
            }
            return;
          }

          const hitConstraint = this.hitTestConstraints(sx, sy);
          const hitBody = this.hitTestBodies(wRaw.x, wRaw.y);

          if (
            hitConstraint &&
            (!hitBody || hitConstraint.kind === "pin" || hitConstraint.kind === "weld")
          ) {
            this.selectObject("constraint", hitConstraint.id);
            return;
          }

          if (hitBody) {
            this.selectObject("body", hitBody.id);
            if (this.playing) {
              if (hitBody.type === "dynamic") {
                this.dragAction = {
                  kind: "live-tug",
                  body: hitBody,
                  localAnchor: hitBody.worldToLocal(wRaw),
                  targetW: wRaw,
                };
              }
            } else {
              this.pushUndo();
              this.dragAction = {
                kind: "gizmo",
                mode: "move-xy",
                target: hitBody,
                isField: false,
                startW: wRaw,
                origX: hitBody.x,
                origY: hitBody.y,
                origAngle: hitBody.angle,
              };
            }
            return;
          }

          const hitField = this.hitTestFields(wRaw.x, wRaw.y);
          if (hitField) {
            this.selectObject("field", hitField.id);
            if (!this.playing) {
              this.pushUndo();
              this.dragAction = {
                kind: "gizmo",
                mode: "move-xy",
                target: hitField,
                isField: true,
                startW: wRaw,
                origX: hitField.x,
                origY: hitField.y,
                origAngle: hitField.angle,
              };
            }
            return;
          }

          this.selectObject(null, null);
        } else if (this.activeTool === "particle") {
          if (this.playing) this.rewindToEdit();
          this.pushUndo();
          const p = this.world.addBody({
            name: `${L("质点 m_", "Particle m_")}${this.world.bodies.length + 1}`,
            shape: "particle",
            type: "dynamic",
            x: wSnap.x,
            y: wSnap.y,
            radius: 0.16,
            customMass: true,
            mass: 2.0,
            material: "ideal_brass",
            color: "#38d9f5",
          });
          this.commitEditChange();
          this.selectObject("body", p.id);
          this.dragAction = { kind: "author-vel", body: p };
        } else if (this.activeTool === "conveyor") {
          if (this.playing) this.rewindToEdit();
          this.pushUndo();
          this.dragAction = {
            kind: "create-conveyor",
            x0: wSnap.x,
            y0: wSnap.y,
          };
          this.ghost = {
            type: "line",
            x0: wSnap.x,
            y0: wSnap.y,
            x1: wSnap.x + 1,
            y1: wSnap.y,
            color: "#f5ae52",
            label: L("传送带跨度", "Conveyor Span"),
          };
        } else if (this.activeTool === "field") {
          if (this.playing) this.rewindToEdit();
          this.pushUndo();
          this.dragAction = {
            kind: "create-field",
            x0: wSnap.x,
            y0: wSnap.y,
          };
          this.ghost = {
            type: "field",
            x0: wSnap.x,
            y0: wSnap.y,
            x1: wSnap.x,
            y1: wSnap.y,
          };
        } else if (this.activeTool === "optics") {
          if (this.playing) this.rewindToEdit();
          this.pushUndo();
          this.dragAction = {
            kind: "create-optics",
            x0: wSnap.x,
            y0: wSnap.y,
          };
          this.ghost = {
            type: "line",
            x0: wSnap.x,
            y0: wSnap.y,
            x1: wSnap.x + 1.5,
            y1: wSnap.y,
            color: "#38e578",
            label: L("光束发射方向 0°", "Beam Angle 0°"),
          };
        } else if (
          this.activeTool === "box" ||
          this.activeTool === "circle" ||
          this.activeTool === "wedge" ||
          this.activeTool === "arc"
        ) {
          if (this.playing) this.setPlaying(false);
          this.pushUndo();
          this.dragAction = {
            kind: "create-shape",
            shape: this.activeTool,
            x0: wSnap.x,
            y0: wSnap.y,
            isStatic: e.shiftKey,
          };
          this.ghost = {
            type: this.activeTool,
            x0: wSnap.x,
            y0: wSnap.y,
            x1: wSnap.x,
            y1: wSnap.y,
          };
        } else if (this.activeTool === "velocity") {
          if (this.playing) this.rewindToEdit();
          const b = this.hitTestBodies(wRaw.x, wRaw.y);
          if (!b || b.type === "static") {
            this.showToast(
              L("请点击动态质点或刚体以赋予初速度 v₀", "Click a dynamic body or particle to assign initial velocity v₀")
            );
            return;
          }
          this.pushUndo();
          this.selectObject("body", b.id);
          this.dragAction = { kind: "author-vel", body: b };
        } else if (this.activeTool === "force") {
          if (this.playing) this.rewindToEdit();
          const b = this.hitTestBodies(wRaw.x, wRaw.y);
          if (!b || b.type !== "dynamic") {
            this.showToast(
              L("请点击动态质点或刚体的作用点以施加外力 F", "Click an application point on a dynamic body to apply force F")
            );
            return;
          }
          this.pushUndo();
          const distCoM = Math.hypot(wRaw.x - b.x, wRaw.y - b.y);
          const localAnchor =
            distCoM < 0.16 || b.shape === "particle"
              ? { x: 0, y: 0 }
              : b.worldToLocal(wRaw);
          const newF = b.addForce({
            fx: 0,
            fy: 0,
            localAnchor,
            space: "world",
          });
          this.selectObject("body", b.id);
          this.dragAction = {
            kind: "force-tip",
            body: b,
            force: newF,
          };
        } else if (this.activeTool === "pin") {
          if (this.playing) this.rewindToEdit();
          this.createPinOrWeldAt(wRaw.x, wRaw.y, "pin");
        } else if (this.activeTool === "weld") {
          if (this.playing) this.rewindToEdit();
          this.createPinOrWeldAt(wRaw.x, wRaw.y, "weld");
        } else if (this.activeTool === "prismatic") {
          if (this.playing) this.rewindToEdit();
          const b = this.hitTestBodies(wRaw.x, wRaw.y);
          if (!b || b.type !== "dynamic") {
            this.showToast(
              L("请在动态刚体上按住沿所需导轨方向拖拽", "Drag on a dynamic body along the desired guide rail direction")
            );
            return;
          }
          this.pushUndo();
          this.dragAction = {
            kind: "create-prismatic",
            bodyB: b,
            startW: wRaw,
          };
          this.ghost = {
            type: "line",
            x0: wRaw.x,
            y0: wRaw.y,
            x1: wRaw.x + 1,
            y1: wRaw.y,
            color: "#38d9f5",
            label: L("导轨方向", "Guide Axis"),
          };
        } else if (
          this.activeTool === "spring" ||
          this.activeTool === "rod" ||
          this.activeTool === "pulley"
        ) {
          if (this.playing) this.rewindToEdit();
          const bA = this.hitTestBodies(wRaw.x, wRaw.y);
          if (this.activeTool === "pulley" && (!bA || bA.type !== "dynamic")) {
            this.showToast(
              L("请从第一个动态刚体拖拽至第二个动态刚体", "Drag from the first dynamic body to a second dynamic body")
            );
            return;
          }
          const startPt = bA ? wRaw : wSnap;
          this.pushUndo();
          this.dragAction = {
            kind: "create-link",
            linkType: this.activeTool,
            bodyA: bA,
            localA: bA ? bA.worldToLocal(startPt) : { ...startPt },
            startW: startPt,
          };
          this.ghost = {
            type: "line",
            x0: startPt.x,
            y0: startPt.y,
            x1: startPt.x,
            y1: startPt.y,
            color: this.activeTool === "spring" ? "#f5ae52" : "#38d9f5",
          };
        }
      });

      window.addEventListener("pointermove", (e) => {
        const rect = this.canvas.getBoundingClientRect();
        const sx = e.clientX - rect.left;
        const sy = e.clientY - rect.top;
        const wRaw = this.renderer.screenToWorld(sx, sy);
        const wSnap = this.renderer.snapPoint(wRaw.x, wRaw.y, e.altKey);

        if (sx >= 0 && sx <= rect.width && sy >= 0 && sy <= rect.height) {
          const p = Physika.I18n ? Number(Physika.I18n.settings.precision) || 3 : 3;
          this.elCursorCoords.textContent = `X: ${wRaw.x.toFixed(p)} m   Y: ${wRaw.y.toFixed(p)} m`;
          const hb = this.hitTestBodies(wRaw.x, wRaw.y);
          this.hoverBodyId = hb ? hb.id : null;
        }

        if (!this.dragAction) return;
        const act = this.dragAction;

        if (act.kind === "pan") {
          this.renderer.camX = act.camX0 - (sx - act.startSx) / this.renderer.ppm;
          this.renderer.camY = act.camY0 + (sy - act.startSy) / this.renderer.ppm;
        } else if (act.kind === "gizmo") {
          const t = act.target;
          if (act.mode === "rotate") {
            let ang = Math.atan2(wRaw.y - t.y, wRaw.x - t.x);
            if (e.shiftKey) {
              const step = (15 * Math.PI) / 180;
              ang = Math.round(ang / step) * step;
            }
            t.angle = ang;
          } else {
            const dx = wRaw.x - act.startW.x;
            const dy = wRaw.y - act.startW.y;
            const nx = act.origX + (act.mode === "move-y" ? 0 : dx);
            const ny = act.origY + (act.mode === "move-x" ? 0 : dy);
            const snapped = this.renderer.snapPoint(nx, ny, e.altKey);
            if (act.mode !== "move-y") t.x = snapped.x;
            if (act.mode !== "move-x") t.y = snapped.y;
          }
          if (!act.isField && t.updateWorldTransform) t.updateWorldTransform();
          this.commitEditChange();
          this.rebuildInspector();
        } else if (act.kind === "vel-tip" || act.kind === "author-vel") {
          const b = act.body;
          let vx = (wRaw.x - b.x) / this.renderer.velScale;
          let vy = (wRaw.y - b.y) / this.renderer.velScale;
          if (Math.hypot(vx, vy) < 0.25) {
            vx = 0;
            vy = 0;
          } else if (e.shiftKey) {
            vx = Math.round(vx * 2) / 2;
            vy = Math.round(vy * 2) / 2;
          }
          b.vx = vx;
          b.vy = vy;
          this.commitEditChange();
          this.rebuildInspector();
        } else if (act.kind === "force-tip") {
          const b = act.body;
          const f = act.force;
          const wp = b.localToWorld(f.localAnchor);
          let fxW = (wRaw.x - wp.x) / this.renderer.forceScale;
          let fyW = (wRaw.y - wp.y) / this.renderer.forceScale;
          if (e.shiftKey) {
            fxW = Math.round(fxW);
            fyW = Math.round(fyW);
          }
          if (f.space === "local") {
            const loc = Vec2.rotate({ x: fxW, y: fyW }, -b.angle);
            f.fx = loc.x;
            f.fy = loc.y;
          } else {
            f.fx = fxW;
            f.fy = fyW;
          }
          this.commitEditChange();
          this.rebuildInspector();
        } else if (act.kind === "live-tug") {
          act.targetW = wRaw;
        } else if (act.kind === "create-shape" || act.kind === "create-field") {
          this.ghost.x1 = wSnap.x;
          this.ghost.y1 = wSnap.y;
          this.ghost.isStatic = e.shiftKey;
        } else if (act.kind === "create-conveyor") {
          this.ghost.x1 = wSnap.x;
          this.ghost.y1 = wSnap.y;
          const span = Math.hypot(wSnap.x - act.x0, wSnap.y - act.y0);
          const ang = ((Math.atan2(wSnap.y - act.y0, wSnap.x - act.x0) * 180) / Math.PI).toFixed(0);
          this.ghost.label = `${L("带长", "Span")} ${span.toFixed(2)}m · ${ang}°`;
        } else if (act.kind === "create-optics") {
          this.ghost.x1 = wRaw.x;
          this.ghost.y1 = wRaw.y;
          const ang = ((Math.atan2(wRaw.y - act.y0, wRaw.x - act.x0) * 180) / Math.PI).toFixed(1);
          this.ghost.label = `${L("光束倾角", "Beam Angle")} ${ang}°`;
        } else if (act.kind === "create-prismatic") {
          this.ghost.x1 = wSnap.x;
          this.ghost.y1 = wSnap.y;
          const angDeg = (
            (Math.atan2(wSnap.y - act.startW.y, wSnap.x - act.startW.x) * 180) /
            Math.PI
          ).toFixed(0);
          this.ghost.label = `${L("导轨倾角", "Guide Angle")} ${angDeg}°`;
        } else if (act.kind === "create-link") {
          const bHover = this.hitTestBodies(wRaw.x, wRaw.y);
          const endPt = bHover ? wRaw : wSnap;
          this.ghost.x1 = endPt.x;
          this.ghost.y1 = endPt.y;
          const d = Math.hypot(endPt.x - act.startW.x, endPt.y - act.startW.y);
          this.ghost.label = `L = ${d.toFixed(2)} m`;
        }
      });

      window.addEventListener("pointerup", (e) => {
        if (!this.dragAction) return;
        const act = this.dragAction;
        const rect = this.canvas.getBoundingClientRect();
        const wRaw = this.renderer.screenToWorld(
          e.clientX - rect.left,
          e.clientY - rect.top
        );
        const wSnap = this.renderer.snapPoint(wRaw.x, wRaw.y, e.altKey);

        if (act.kind === "create-conveyor" && this.ghost) {
          const dx = this.ghost.x1 - act.x0;
          const dy = this.ghost.y1 - act.y0;
          const dist = Math.hypot(dx, dy);
          const span = Math.max(2.0, dist + 0.7);
          const ang = dist > 0.1 ? Math.atan2(dy, dx) : 0;
          const cx = dist > 0.1 ? (act.x0 + this.ghost.x1) * 0.5 : act.x0;
          const cy = dist > 0.1 ? (act.y0 + this.ghost.y1) * 0.5 : act.y0;

          const conv = this.world.addBody({
            name: `${L("传送带_", "Conveyor_")}${this.world.bodies.length + 1}`,
            shape: "conveyor",
            type: "static",
            x: cx,
            y: cy,
            angle: ang,
            width: Number(span.toFixed(2)),
            height: 0.68,
            beltSpeed: 3.5,
            beltAccel: 0.0,
            muStatic: 0.5,
            muDynamic: 0.4,
            restitution: 0.0,
          });
          this.commitEditChange();
          this.selectObject("body", conv.id);
          this.showToast(
            L("已创建传送带（右侧检查器可调带速 v、带加速度 a 与摩擦系数）", "Created conveyor belt (adjust speed v, acceleration a & friction in Inspector)")
          );
        } else if (act.kind === "create-field" && this.ghost) {
          const dx = this.ghost.x1 - act.x0;
          const dy = this.ghost.y1 - act.y0;
          const w = Math.max(1.2, Math.abs(dx));
          const h = Math.max(1.2, Math.abs(dy));
          const cx = Math.abs(dx) < 0.08 ? act.x0 : (act.x0 + this.ghost.x1) * 0.5;
          const cy = Math.abs(dy) < 0.08 ? act.y0 : (act.y0 + this.ghost.y1) * 0.5;

          const fz = this.world.addField({
            name: `${L("有界场区_", "FieldZone_")}${this.world.fields.length + 1}`,
            shape: "rect",
            x: cx,
            y: cy,
            width: Number(w.toFixed(2)),
            height: Number(h.toFixed(2)),
            bz: 1.5,
            ex: 0,
            ey: 0,
          });
          this.commitEditChange();
          this.selectObject("field", fz.id);
          this.showToast(
            L("已创建有界电磁场区（右侧可调 Bz、Ex/Ey、圆形边界或交变频率）", "Created bounded EM field zone (edit Bz, Ex/Ey, shape & AC frequency in Inspector)")
          );
        } else if (act.kind === "create-optics" && this.ghost) {
          const dx = this.ghost.x1 - act.x0;
          const dy = this.ghost.y1 - act.y0;
          const ang = Math.hypot(dx, dy) > 0.06 ? Math.atan2(dy, dx) : 0;
          const rs = this.world.addRaySource({
            name: `${L("光学光源_", "RaySource_")}${this.world.raySources.length + 1}`,
            x: act.x0,
            y: act.y0,
            angle: ang,
            mode: "parallel",
            rayCount: 7,
            spread: 1.4,
            wavelengthNm: 532,
          });
          this.commitEditChange();
          this.selectObject("ray", rs.id);
          this.showToast(
            L("已创建平行激光束（右侧可切换为白光色散束、单束激光或点光源扇束）", "Created collimated laser beam (switchable to White-Light, Single Ray, or Fan)")
          );
        } else if (act.kind === "create-shape" && this.ghost) {
          const dx = this.ghost.x1 - act.x0;
          const dy = this.ghost.y1 - act.y0;
          const isStatic = e.shiftKey || act.isStatic;

          if (act.shape === "box" || act.shape === "wedge") {
            const w = Math.max(0.4, Math.abs(dx));
            const h = Math.max(0.3, Math.abs(dy));
            const cx = Math.abs(dx) < 0.08 ? act.x0 : (act.x0 + this.ghost.x1) * 0.5;
            const cy = Math.abs(dy) < 0.08 ? act.y0 : (act.y0 + this.ghost.y1) * 0.5;

            const newBody = this.world.addBody({
              name:
                act.shape === "wedge"
                  ? isStatic
                    ? L("固定光滑斜面", "Fixed Smooth Ramp")
                    : L("自由可动楔块", "Movable Wedge")
                  : isStatic
                  ? L("理想固定导轨", "Ideal Fixed Rail")
                  : L("理想矩形刚体", "Ideal Box Body"),
              shape: act.shape,
              type: isStatic ? "static" : "dynamic",
              x: cx,
              y: cy,
              width: w,
              height: h,
              flipX: dx < 0,
              material: "ideal",
            });
            this.commitEditChange();
            this.selectObject("body", newBody.id);
          } else if (act.shape === "circle") {
            const r = Math.max(0.22, Math.hypot(dx, dy));
            const newBody = this.world.addBody({
              name: isStatic ? L("固定圆桩", "Fixed Pillar") : L("理想圆盘", "Ideal Disc"),
              shape: "circle",
              type: isStatic ? "static" : "dynamic",
              x: act.x0,
              y: act.y0,
              radius: r,
              material: isStatic ? "ideal" : "ideal_brass",
            });
            this.commitEditChange();
            this.selectObject("body", newBody.id);
          } else if (act.shape === "arc") {
            const r = Math.max(0.6, Math.hypot(dx, dy));
            const newArc = this.world.addBody({
              name: isStatic ? L("光滑固定圆弧轨", "Fixed Smooth Arc Track") : L("可动光滑半圆槽", "Movable Semicircular Bowl"),
              shape: "arc",
              type: isStatic ? "static" : "dynamic",
              x: act.x0,
              y: act.y0,
              radius: r,
              arcStart: Math.PI,
              arcSweep: Math.PI,
              wallThickness: 0.18,
              material: "ideal",
            });
            this.commitEditChange();
            this.selectObject("body", newArc.id);
          }
        } else if (act.kind === "create-prismatic") {
          let ax = wSnap.x - act.startW.x;
          let ay = wSnap.y - act.startW.y;
          if (Math.hypot(ax, ay) < 0.1) {
            ax = 1;
            ay = 0;
          }
          const pris = this.world.addConstraint(
            new PrismaticJoint({
              bodyAId: null,
              localA: { x: act.bodyB.x, y: act.bodyB.y },
              localAxisA: Vec2.normalize({ x: ax, y: ay }),
              bodyBId: act.bodyB.id,
              localB: { x: 0, y: 0 },
              lockRotation: true,
              guideLength: Math.max(5.0, Math.hypot(ax, ay) * 2.4),
            })
          );
          Physika.I18n?.translateWorldEntities(this.world);
          this.commitEditChange();
          this.selectObject("constraint", pris.id);
          this.showToast(
            L(`已为「${act.bodyB.name}」添加无摩擦直线导轨副`, `Added frictionless slider guide to "${act.bodyB.name}"`)
          );
        } else if (act.kind === "create-link") {
          const bB = this.hitTestBodies(wRaw.x, wRaw.y);
          const endPt = bB ? wRaw : wSnap;
          const dist = Math.hypot(endPt.x - act.startW.x, endPt.y - act.startW.y);

          if (dist > 0.12 && (act.bodyA || bB)) {
            if (act.linkType === "spring") {
              const sp = this.world.addConstraint(
                new SpringJoint({
                  bodyAId: act.bodyA ? act.bodyA.id : null,
                  localA: act.localA,
                  bodyBId: bB ? bB.id : null,
                  localB: bB ? bB.worldToLocal(endPt) : { ...endPt },
                  restLength: Number(dist.toFixed(3)),
                  stiffness: 50,
                  damping: 0.0,
                })
              );
              Physika.I18n?.translateWorldEntities(this.world);
              this.commitEditChange();
              this.selectObject("constraint", sp.id);
            } else if (act.linkType === "rod") {
              const rod = this.world.addConstraint(
                new DistanceJoint({
                  bodyAId: act.bodyA ? act.bodyA.id : null,
                  localA: act.localA,
                  bodyBId: bB ? bB.id : null,
                  localB: bB ? bB.worldToLocal(endPt) : { ...endPt },
                  length: Number(dist.toFixed(3)),
                })
              );
              Physika.I18n?.translateWorldEntities(this.world);
              this.commitEditChange();
              this.selectObject("constraint", rod.id);
            } else if (act.linkType === "pulley") {
              if (bB && bB.type === "dynamic" && act.bodyA && bB.id !== act.bodyA.id) {
                const isPinned = (id) =>
                  this.world.constraints.some(
                    (c) => c.kind === "pin" && (c.bodyAId === id || c.bodyBId === id)
                  );
                if (isPinned(act.bodyA.id) && isPinned(bB.id)) {
                  const rA = act.bodyA.radius || act.bodyA.width * 0.5 || 0.5;
                  const rB = bB.radius || bB.width * 0.5 || 0.5;
                  const gear = this.world.addConstraint(
                    new GearJoint({
                      bodyAId: act.bodyA.id,
                      bodyBId: bB.id,
                      ratio: Number((rB / rA).toFixed(3)),
                    })
                  );
                  Physika.I18n?.translateWorldEntities(this.world);
                  this.commitEditChange();
                  this.selectObject("constraint", gear.id);
                  this.showToast(
                    L("已为两铰接转子建立理想啮合齿轮副", "Created meshing gear pair between pinned rotors")
                  );
                } else {
                  const pAw = act.bodyA.localToWorld(act.localA);
                  const pBw = endPt;
                  const topY = Math.max(pAw.y, pBw.y) + 2.6;
                  const sA = { x: pAw.x, y: topY };
                  const sB = { x: pBw.x, y: topY };
                  const totLen =
                    Math.hypot(pAw.x - sA.x, pAw.y - sA.y) +
                    Math.hypot(pBw.x - sB.x, pBw.y - sB.y);
                  const pul = this.world.addConstraint(
                    new PulleyJoint({
                      bodyAId: act.bodyA.id,
                      localA: act.localA,
                      pulleyA: sA,
                      bodyBId: bB.id,
                      localB: bB.worldToLocal(pBw),
                      pulleyB: sB,
                      totalLength: Number(totLen.toFixed(3)),
                    })
                  );
                  Physika.I18n?.translateWorldEntities(this.world);
                  this.commitEditChange();
                  this.selectObject("constraint", pul.id);
                }
              } else {
                this.showToast(
                  L("终点需落在另一个动态刚体上", "Release on a second dynamic body")
                );
              }
            }
          }
        } else if (act.kind === "force-tip") {
          if (Math.hypot(act.force.fx, act.force.fy) < 0.2) {
            act.body.forces = act.body.forces.filter((f) => f.id !== act.force.id);
            this.commitEditChange();
            this.rebuildInspector();
          }
        }

        this.dragAction = null;
        this.ghost = null;
      });
    }

    createPinOrWeldAt(wx, wy, kind) {
      const hits = this.world.bodies.filter((b) =>
        b.containsPoint(wx, wy, 5 / this.renderer.ppm)
      );
      if (hits.length === 0) {
        this.showToast(
          kind === "weld"
            ? L("请点击刚体内部或两刚体重叠处以添加固接焊缝", "Click inside a body or overlap of two bodies to place a rigid weld")
            : L("请点击刚体内部或两刚体重叠处以添加铰链", "Click inside a body or overlap of two bodies to place a pin joint")
        );
        return;
      }

      this.pushUndo();
      const Cls = kind === "weld" ? WeldJoint : PinJoint;
      let joint;
      if (hits.length >= 2) {
        const bA = hits[hits.length - 2];
        const bB = hits[hits.length - 1];
        joint = this.world.addConstraint(
          new Cls({
            bodyAId: bA.id,
            localA: bA.worldToLocal({ x: wx, y: wy }),
            bodyBId: bB.id,
            localB: bB.worldToLocal({ x: wx, y: wy }),
          })
        );
        this.showToast(
          kind === "weld"
            ? L(`已固接「${bA.name}」与「${bB.name}」`, `Welded "${bA.name}" and "${bB.name}"`)
            : L(`已铰接「${bA.name}」与「${bB.name}」`, `Pinned "${bA.name}" and "${bB.name}"`)
        );
      } else {
        const b = hits[0];
        joint = this.world.addConstraint(
          new Cls({
            bodyAId: null,
            localA: { x: wx, y: wy },
            bodyBId: b.id,
            localB: b.worldToLocal({ x: wx, y: wy }),
          })
        );
        this.showToast(
          kind === "weld"
            ? L(`已将「${b.name}」固接固定至空间`, `Welded "${b.name}" to world`)
            : L(`已将「${b.name}」铰接固定至空间`, `Pinned "${b.name}" to world`)
        );
      }
      Physika.I18n?.translateWorldEntities(this.world);
      this.commitEditChange();
      this.selectObject("constraint", joint.id);
    }

    /* ==================== SELECTION & INSPECTOR ==================== */

    selectObject(kind, id) {
      this.selection = kind && id ? { kind, id } : null;
      this.rebuildInspector();
      this.refreshOutliner();
    }

    deleteSelected() {
      if (!this.selection) return;
      if (this.playing) this.rewindToEdit();
      this.pushUndo();

      if (this.selection.kind === "body") {
        this.world.removeBody(this.selection.id);
      } else if (this.selection.kind === "field") {
        this.world.removeField(this.selection.id);
      } else if (this.selection.kind === "ray") {
        this.world.removeRaySource(this.selection.id);
      } else {
        this.world.removeConstraint(this.selection.id);
      }
      this.selection = null;
      this.commitEditChange();
      this.rebuildInspector();
      this.showToast(L("已删除选中对象", "Deleted selected object"));
    }

    duplicateSelected() {
      if (!this.selection) return;
      if (this.playing) this.rewindToEdit();
      const copySuffix = L("_副本", "_Copy");

      if (this.selection.kind === "body") {
        const orig = this.world.getBodyById(this.selection.id);
        if (!orig) return;
        this.pushUndo();
        const data = orig.serialize();
        delete data.id;
        data.name = `${orig.name}${copySuffix}`;
        data.x += 0.5;
        data.y += 0.5;
        const copy = this.world.addBody(data);
        this.commitEditChange();
        this.selectObject("body", copy.id);
        this.showToast(L(`已复制「${copy.name}」`, `Duplicated "${copy.name}"`));
      } else if (this.selection.kind === "field") {
        const orig = this.world.getFieldById(this.selection.id);
        if (!orig) return;
        this.pushUndo();
        const data = orig.serialize();
        delete data.id;
        data.name = `${orig.name}${copySuffix}`;
        data.x += 0.6;
        data.y += 0.4;
        const copy = this.world.addField(data);
        this.commitEditChange();
        this.selectObject("field", copy.id);
        this.showToast(L(`已复制场区「${copy.name}」`, `Duplicated field "${copy.name}"`));
      } else if (this.selection.kind === "ray") {
        const orig = this.world.getRaySourceById(this.selection.id);
        if (!orig) return;
        this.pushUndo();
        const data = orig.serialize();
        delete data.id;
        data.name = `${orig.name}${copySuffix}`;
        data.y += 0.5;
        const copy = this.world.addRaySource(data);
        this.commitEditChange();
        this.selectObject("ray", copy.id);
        this.showToast(L(`已复制光源「${copy.name}」`, `Duplicated ray source "${copy.name}"`));
      }
    }

    refreshOutliner() {
      if (!this.elOutliner) return;
      this.elOutliner.innerHTML = "";

      for (const rs of this.world.raySources) {
        const row = document.createElement("div");
        const isSel =
          this.selection?.kind === "ray" && this.selection.id === rs.id;
        row.className = `outliner-row${isSel ? " selected" : ""}`;
        row.innerHTML = `
          <span>🔦 ${rs.name}</span>
          <span class="outliner-tag">${L("光源", "Ray")}</span>
        `;
        row.addEventListener("click", () => {
          this.selectObject("ray", rs.id);
          this.panelTabs[0].click();
        });
        this.elOutliner.appendChild(row);
      }

      for (const fz of this.world.fields) {
        const row = document.createElement("div");
        const isSel =
          this.selection?.kind === "field" && this.selection.id === fz.id;
        row.className = `outliner-row${isSel ? " selected" : ""}`;
        row.innerHTML = `
          <span>🧲 ${fz.name}</span>
          <span class="outliner-tag">${L("场区", "Field")}</span>
        `;
        row.addEventListener("click", () => {
          this.selectObject("field", fz.id);
          this.panelTabs[0].click();
        });
        this.elOutliner.appendChild(row);
      }

      for (const b of this.world.bodies) {
        const row = document.createElement("div");
        const isSel =
          this.selection?.kind === "body" && this.selection.id === b.id;
        row.className = `outliner-row${isSel ? " selected" : ""}`;
        row.innerHTML = `
          <span>${b.shape === "conveyor" ? "⚙️ " : ""}${b.name}</span>
          <span class="outliner-tag">${b.type === "static" ? L("固定", "Static") : `${b.mass.toFixed(1)}kg`}</span>
        `;
        row.addEventListener("click", () => {
          this.selectObject("body", b.id);
          this.panelTabs[0].click();
        });
        this.elOutliner.appendChild(row);
      }

      for (const c of this.world.constraints) {
        const row = document.createElement("div");
        const isSel =
          this.selection?.kind === "constraint" && this.selection.id === c.id;
        row.className = `outliner-row${isSel ? " selected" : ""}`;
        row.innerHTML = `
          <span>🔗 ${c.name}</span>
          <span class="outliner-tag">${c.kind}</span>
        `;
        row.addEventListener("click", () => {
          this.selectObject("constraint", c.id);
          this.panelTabs[0].click();
        });
        this.elOutliner.appendChild(row);
      }

      const fCount = this.world.fields.length;
      const rCount = this.world.raySources.length;
      const fTxt = fCount > 0 ? ` · ${L("场", "Fields")} ${fCount}` : "";
      const rTxt = rCount > 0 ? ` · ${L("光", "Rays")} ${rCount}` : "";
      this.elStatCounts.textContent = `${L("刚体", "Bodies")} ${this.world.bodies.length} · ${L("约束", "Joints")} ${this.world.constraints.length}${fTxt}${rTxt}`;
    }

    rebuildInspector() {
      if (!this.selection) {
        this.elInspectorEmpty.classList.remove("hidden");
        this.elInspectorContent.innerHTML = "";
        return;
      }

      this.elInspectorEmpty.classList.add("hidden");

      if (this.selection.kind === "body") {
        const b = this.world.getBodyById(this.selection.id);
        if (!b) {
          this.selection = null;
          this.rebuildInspector();
          return;
        }
        this.renderBodyInspector(b);
      } else if (this.selection.kind === "field") {
        const fz = this.world.getFieldById(this.selection.id);
        if (!fz) {
          this.selection = null;
          this.rebuildInspector();
          return;
        }
        this.renderFieldInspector(fz);
      } else if (this.selection.kind === "ray") {
        const rs = this.world.getRaySourceById(this.selection.id);
        if (!rs) {
          this.selection = null;
          this.rebuildInspector();
          return;
        }
        this.renderRaySourceInspector(rs);
      } else {
        const c = this.world.getConstraintById(this.selection.id);
        if (!c) {
          this.selection = null;
          this.rebuildInspector();
          return;
        }
        this.renderConstraintInspector(c);
      }
    }

    renderFieldInspector(fz) {
      const deg = ((fz.angle * 180) / Math.PI).toFixed(1);
      const sizeHtml =
        fz.shape === "circle"
          ? `<label class="prop-field" style="margin-top:7px">
              <span>${L("场区半径 R (m)", "Zone Radius R (m)")}</span>
              <input data-fz="radius" type="number" step="0.2" min="0.2" value="${fz.radius.toFixed(2)}" />
            </label>`
          : `<div class="prop-grid-2" style="margin-top:7px">
              <label class="prop-field">
                <span>${L("场宽 W (m)", "Width W (m)")}</span>
                <input data-fz="width" type="number" step="0.2" min="0.2" value="${fz.width.toFixed(2)}" />
              </label>
              <label class="prop-field">
                <span>${L("场高 H (m)", "Height H (m)")}</span>
                <input data-fz="height" type="number" step="0.2" min="0.2" value="${fz.height.toFixed(2)}" />
              </label>
            </div>`;

      this.elInspectorContent.innerHTML = `
        <div class="prop-section">
          <div class="section-header">${L("有界电磁场区属性 (FIELD ZONE)", "Bounded EM Field Zone")}</div>
          <label class="prop-field" style="margin-bottom:7px">
            <span>${L("场区名称", "Zone Name")}</span>
            <input data-fz="name" type="text" value="${fz.name}" />
          </label>
          <label class="prop-field">
            <span>${L("边界几何形状", "Boundary Shape")}</span>
            <select data-fz="shape">
              <option value="rect" ${fz.shape === "rect" ? "selected" : ""}>${L("矩形有界场区", "Rectangular Zone")}</option>
              <option value="circle" ${fz.shape === "circle" ? "selected" : ""}>${L("圆形有界场区", "Circular Zone")}</option>
            </select>
          </label>
          <div class="prop-grid-3" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("中心 X (m)", "Center X (m)")}</span>
              <input data-fz="x" type="number" step="0.2" value="${fz.x.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("中心 Y (m)", "Center Y (m)")}</span>
              <input data-fz="y" type="number" step="0.2" value="${fz.y.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("旋转 θ (°)", "Angle θ (°)")}</span>
              <input data-fz="angleDeg" type="number" step="15" value="${deg}" />
            </label>
          </div>
          ${sizeHtml}
          <div class="quick-chip-row">
            <button id="ins-dup-fz" class="mini-chip">${L("复制场区 (Ctrl+D)", "Duplicate (Ctrl+D)")}</button>
            <button id="ins-del-fz" class="mini-chip danger">${L("删除 (Del)", "Delete (Del)")}</button>
          </div>
        </div>

        <div class="prop-section">
          <div class="section-header">${L("场强分量与交变调制", "Field Components & AC Modulation")}</div>
          <div class="prop-grid-3">
            <label class="prop-field">
              <span>${L("磁场 Bz (T)", "Magnetic Bz (T)")}</span>
              <input data-fz="bz" type="number" step="0.2" value="${fz.bz.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("电场 Ex (N/C)", "E-Field Ex (N/C)")}</span>
              <input data-fz="ex" type="number" step="1" value="${fz.ex.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("电场 Ey (N/C)", "E-Field Ey (N/C)")}</span>
              <input data-fz="ey" type="number" step="1" value="${fz.ey.toFixed(2)}" />
            </label>
          </div>
          <div class="prop-grid-2" style="margin-top:6px">
            <label class="prop-field">
              <span>${L("梯度 ∂Bz/∂x (T/m)", "Grad ∂Bz/∂x (T/m)")}</span>
              <input data-fz="gradBx" type="number" step="0.1" value="${(fz.gradBx || 0).toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("梯度 ∂Bz/∂y (T/m)", "Grad ∂Bz/∂y (T/m)")}</span>
              <input data-fz="gradBy" type="number" step="0.1" value="${(fz.gradBy || 0).toFixed(2)}" />
            </label>
          </div>
          <div style="margin-top:5px;font-size:10px;color:var(--text-muted)">
            ${L(
              "注：Bz &gt; 0 为垂直纸面向外 (⊙)，Bz &lt; 0 为垂直纸面向里 (⊗)；同时设 E 与 Bz 即构成正交复合场/速度选择器(v=E/B)。",
              "Note: Bz &gt; 0 points out of page (⊙), Bz &lt; 0 into page (⊗); setting both E and Bz forms a crossed E×B velocity selector (v = E/B)."
            )}
          </div>
          <label class="prop-field" style="margin-top:8px">
            <span>${L("时变波形 (用于回旋加速器交变加速缝)", "Time Waveform (Cyclotron RF Gap)")}</span>
            <select data-fz="waveform">
              <option value="constant" ${fz.waveform !== "sine" ? "selected" : ""}>${L("稳恒匀强场", "Steady Uniform Field")}</option>
              <option value="sine" ${fz.waveform === "sine" ? "selected" : ""}>${L("正弦交变场 cos(2πft + φ)", "AC Sinusoidal cos(2πft + φ)")}</option>
            </select>
          </label>
          ${
            fz.waveform === "sine"
              ? `<div class="prop-grid-2" style="margin-top:6px">
                  <label class="prop-field">
                    <span>${L("交变频率 f (Hz)", "AC Freq f (Hz)")}</span>
                    <input data-fz="freq" type="number" step="0.05" min="0.02" value="${fz.freq.toFixed(4)}" />
                  </label>
                  <label class="prop-field">
                    <span>${L("初相位 φ (°)", "Phase φ (°)")}</span>
                    <input data-fz="phaseDeg" type="number" step="15" value="${fz.phaseDeg.toFixed(0)}" />
                  </label>
                </div>`
              : ""
          }
        </div>
      `;

      const applyFieldProp = (el, live) => {
        const k = el.getAttribute("data-fz");
        const v = el.value;
        if (live && (v === "" || v === "-" || Number.isNaN(parseFloat(v)))) return;
        if (k === "name") fz.name = v || fz.name;
        else if (k === "shape") fz.shape = v;
        else if (k === "x") fz.x = parseFloat(v) || 0;
        else if (k === "y") fz.y = parseFloat(v) || 0;
        else if (k === "angleDeg") fz.angle = ((parseFloat(v) || 0) * Math.PI) / 180;
        else if (k === "width") fz.width = Math.max(0.2, parseFloat(v) || 2);
        else if (k === "height") fz.height = Math.max(0.2, parseFloat(v) || 2);
        else if (k === "radius") fz.radius = Math.max(0.2, parseFloat(v) || 1.5);
        else if (k === "bz") fz.bz = parseFloat(v) || 0;
        else if (k === "gradBx") fz.gradBx = parseFloat(v) || 0;
        else if (k === "gradBy") fz.gradBy = parseFloat(v) || 0;
        else if (k === "ex") fz.ex = parseFloat(v) || 0;
        else if (k === "ey") fz.ey = parseFloat(v) || 0;
        else if (k === "waveform") fz.waveform = v;
        else if (k === "freq") fz.freq = Math.max(0.01, parseFloat(v) || 1);
        else if (k === "phaseDeg") fz.phaseDeg = parseFloat(v) || 0;
      };

      let liveUndoPushed = false;
      this.elInspectorContent.querySelectorAll("[data-fz]").forEach((el) => {
        // Live numeric update while typing / spinning (lattice ⊙/⊗ & label refresh instantly)
        if (el.type === "number") {
          el.addEventListener("input", () => {
            if (this.playing) return;
            if (!liveUndoPushed) {
              this.pushUndo();
              liveUndoPushed = true;
            }
            applyFieldProp(el, true);
            this.commitEditChange();
          });
        }
        el.addEventListener("change", () => {
          if (this.playing) this.rewindToEdit();
          if (!liveUndoPushed) this.pushUndo();
          liveUndoPushed = false;
          const target = this.world.getFieldById(fz.id) || fz;
          if (target !== fz) {
            this.rebuildInspector();
            return;
          }
          applyFieldProp(el, false);
          this.commitEditChange();
          this.rebuildInspector();
        });
      });

      document.getElementById("ins-dup-fz")?.addEventListener("click", () =>
        this.duplicateSelected()
      );
      document.getElementById("ins-del-fz")?.addEventListener("click", () =>
        this.deleteSelected()
      );
    }

    renderRaySourceInspector(rs) {
      const deg = ((rs.angle * 180) / Math.PI).toFixed(1);
      this.elInspectorContent.innerHTML = `
        <div class="prop-section">
          <div class="section-header">${L("几何光学光源属性 (RAY SOURCE)", "Optical Ray Source")}</div>
          <label class="prop-field" style="margin-bottom:7px">
            <span>${L("光源名称", "Source Name")}</span>
            <input data-rs="name" type="text" value="${rs.name}" />
          </label>
          <label class="prop-field">
            <span>${L("光束模式", "Beam Mode")}</span>
            <select data-rs="mode">
              <option value="white" ${rs.mode === "white" ? "selected" : ""}>${L("白光多色色散光束 (7波长彩虹)", "White-Light Dispersion Beam (7λ)")}</option>
              <option value="parallel" ${rs.mode === "parallel" ? "selected" : ""}>${L("平行准直光束 (透镜/面镜成像)", "Collimated Parallel Beam")}</option>
              <option value="single" ${rs.mode === "single" ? "selected" : ""}>${L("单束高准直激光", "Single Laser Ray")}</option>
              <option value="fan" ${rs.mode === "fan" ? "selected" : ""}>${L("点光源扇形发散光束 (全反射)", "Point-Source Diverging Fan (TIR)")}</option>
            </select>
          </label>
          <div class="prop-grid-3" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("位置 X (m)", "Pos X (m)")}</span>
              <input data-rs="x" type="number" step="0.2" value="${rs.x.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("位置 Y (m)", "Pos Y (m)")}</span>
              <input data-rs="y" type="number" step="0.2" value="${rs.y.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("发射角 θ (°)", "Angle θ (°)")}</span>
              <input data-rs="angleDeg" type="number" step="5" value="${deg}" />
            </label>
          </div>
          <div class="prop-grid-3" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("波长 λ (nm)", "λ (nm)")}</span>
              <input data-rs="wavelengthNm" type="number" step="15" min="400" max="700" value="${Math.round(rs.wavelengthNm)}" ${rs.mode === "white" ? "disabled" : ""} />
            </label>
            <label class="prop-field">
              <span>${L("光线数 N", "Rays N")}</span>
              <input data-rs="rayCount" type="number" step="2" min="1" max="25" value="${rs.rayCount}" ${rs.mode === "single" || rs.mode === "white" ? "disabled" : ""} />
            </label>
            <label class="prop-field">
              <span>${L("束宽/张角", "Spread")}</span>
              <input data-rs="spread" type="number" step="0.15" min="0.05" value="${rs.spread.toFixed(2)}" ${rs.mode === "single" || rs.mode === "white" ? "disabled" : ""} />
            </label>
          </div>
          <div class="quick-chip-row">
            <button id="ins-dup-rs" class="mini-chip">${L("复制光源 (Ctrl+D)", "Duplicate (Ctrl+D)")}</button>
            <button id="ins-del-rs" class="mini-chip danger">${L("删除 (Del)", "Delete (Del)")}</button>
          </div>
        </div>
      `;

      const applyRs = (el, live) => {
        const k = el.getAttribute("data-rs");
        const v = el.value;
        if (live && (v === "" || v === "-" || Number.isNaN(parseFloat(v)))) return;
        if (k === "name") rs.name = v || rs.name;
        else if (k === "mode") rs.mode = v;
        else if (k === "x") rs.x = parseFloat(v) || 0;
        else if (k === "y") rs.y = parseFloat(v) || 0;
        else if (k === "angleDeg") rs.angle = ((parseFloat(v) || 0) * Math.PI) / 180;
        else if (k === "wavelengthNm") rs.wavelengthNm = Vec2.clamp(parseFloat(v) || 532, 400, 700);
        else if (k === "rayCount") rs.rayCount = Math.max(1, Math.min(25, Math.round(parseFloat(v) || 7)));
        else if (k === "spread") rs.spread = Math.max(0.05, parseFloat(v) || 1.2);
      };

      this.elInspectorContent.querySelectorAll("[data-rs]").forEach((el) => {
        if (el.type === "number") {
          el.addEventListener("input", () => {
            applyRs(el, true);
            this.commitEditChange();
          });
        }
        el.addEventListener("change", () => {
          this.pushUndo();
          applyRs(el, false);
          this.commitEditChange();
          this.rebuildInspector();
        });
      });

      document.getElementById("ins-dup-rs")?.addEventListener("click", () =>
        this.duplicateSelected()
      );
      document.getElementById("ins-del-rs")?.addEventListener("click", () =>
        this.deleteSelected()
      );
    }

    renderBodyInspector(b) {
      const deg = ((b.angle * 180) / Math.PI).toFixed(1);
      const matOptions = Object.values(MATERIALS)
        .map((m) => {
          const mLabel = Physika.I18n
            ? Physika.I18n.materialName(m.id, m.name)
            : m.name;
          return `<option value="${m.id}" ${b.material === m.id ? "selected" : ""}>${mLabel}</option>`;
        })
        .join("");

      let dimHtml = "";
      if (b.shape === "conveyor") {
        dimHtml = `
          <div class="prop-grid-2" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("总长 L (m)", "Span L (m)")}</span>
              <input data-prop="width" type="number" step="0.2" min="1.0" value="${b.width.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("滚轮直径 H (m)", "Roller Dia H (m)")}</span>
              <input data-prop="height" type="number" step="0.05" min="0.36" value="${b.height.toFixed(2)}" />
            </label>
          </div>
          <div class="prop-grid-2" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("皮带线速度 v (m/s)", "Belt Speed v (m/s)")}</span>
              <input data-prop="beltSpeed" type="number" step="0.5" value="${b.beltSpeed.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("皮带加速度 a (m/s²)", "Belt Accel a (m/s²)")}</span>
              <input data-prop="beltAccel" type="number" step="0.2" value="${b.beltAccel.toFixed(2)}" />
            </label>
          </div>`;
      } else if (b.shape === "particle") {
        dimHtml = `
          <div class="prop-grid-2" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("显示半径 (m)", "Radius (m)")}</span>
              <input data-prop="radius" type="number" step="0.02" min="0.05" value="${b.radius.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("几何类型", "Geometry")}</span>
              <select data-prop="shapeSwitch">
                <option value="particle" selected>${L("理想质点 (I=0)", "Point Mass (I=0)")}</option>
                <option value="circle">${L("切换为圆盘刚体", "Convert to Disc")}</option>
              </select>
            </label>
          </div>`;
      } else if (b.shape === "circle") {
        dimHtml = `
          <div class="prop-grid-2" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("半径 R (m)", "Radius R (m)")}</span>
              <input data-prop="radius" type="number" step="0.05" min="0.06" value="${b.radius.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("截面惯量形态", "Inertia Profile")}</span>
              <select data-prop="hollow">
                <option value="false" ${!b.hollow ? "selected" : ""}>${L("实心柱 (½mR²)", "Solid Cylinder (½mR²)")}</option>
                <option value="true" ${b.hollow ? "selected" : ""}>${L("空心环 (mR²)", "Hollow Hoop (mR²)")}</option>
              </select>
            </label>
          </div>`;
      } else if (b.shape === "arc") {
        const startDeg = Math.round((b.arcStart * 180) / Math.PI);
        const sweepDeg = Math.round((b.arcSweep * 180) / Math.PI);
        dimHtml = `
          <div class="prop-grid-3" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("半径 R (m)", "Radius R (m)")}</span>
              <input data-prop="radius" type="number" step="0.1" min="0.3" value="${b.radius.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("起始角 (°)", "Start (°)")}</span>
              <input data-prop="arcStartDeg" type="number" step="15" value="${startDeg}" />
            </label>
            <label class="prop-field">
              <span>${L("张角 (°)", "Sweep (°)")}</span>
              <input data-prop="arcSweepDeg" type="number" step="15" min="15" max="360" value="${sweepDeg}" />
            </label>
          </div>`;
      } else if (b.shape === "wedge" || b.shape === "polygon") {
        dimHtml = `
          <div class="prop-grid-2" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("多边形形态", "Polygon Shape")}</span>
              <select data-prop="polyMode">
                <option value="wedge" ${b.shape === "wedge" ? "selected" : ""}>${L("直角楔形劈", "Right Wedge")}</option>
                <option value="3" ${b.shape === "polygon" && b.sides === 3 ? "selected" : ""}>${L("正三角形", "Equilateral Triangle")}</option>
                <option value="5" ${b.shape === "polygon" && b.sides === 5 ? "selected" : ""}>${L("正五边形", "Regular Pentagon")}</option>
                <option value="6" ${b.shape === "polygon" && b.sides === 6 ? "selected" : ""}>${L("正六边形", "Regular Hexagon")}</option>
                <option value="8" ${b.shape === "polygon" && b.sides === 8 ? "selected" : ""}>${L("正八边形", "Regular Octagon")}</option>
              </select>
            </label>
            <label class="prop-field">
              <span>${L("尺度 W/R (m)", "Scale W/R (m)")}</span>
              <input data-prop="${b.shape === "wedge" ? "width" : "radius"}" type="number" step="0.1" min="0.15" value="${(b.shape === "wedge" ? b.width : b.radius).toFixed(2)}" />
            </label>
          </div>`;
        if (b.shape === "wedge") {
          dimHtml += `
          <div class="prop-grid-2" style="margin-top:6px">
            <label class="prop-field">
              <span>${L("劈高 H (m)", "Height H (m)")}</span>
              <input data-prop="height" type="number" step="0.1" min="0.15" value="${b.height.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("斜面朝向", "Slope Facing")}</span>
              <select data-prop="flipX">
                <option value="false" ${!b.flipX ? "selected" : ""}>${L("向右倾斜", "Slope Right")}</option>
                <option value="true" ${b.flipX ? "selected" : ""}>${L("向左倾斜", "Slope Left")}</option>
              </select>
            </label>
          </div>`;
        }
      } else {
        dimHtml = `
          <div class="prop-grid-2" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("宽度 W (m)", "Width W (m)")}</span>
              <input data-prop="width" type="number" step="0.1" min="0.1" value="${b.width.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("高度 H (m)", "Height H (m)")}</span>
              <input data-prop="height" type="number" step="0.1" min="0.1" value="${b.height.toFixed(2)}" />
            </label>
          </div>`;
      }

      const conductorSubHtml = b.isConductor
        ? `
          <div class="prop-grid-3" style="margin-top:6px">
            <label class="prop-field">
              <span>${L("有效杆长 L(m)", "Rod Len L(m)")}</span>
              <input data-prop="conductorLength" type="number" step="0.2" min="0.1" value="${b.conductorLength.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("电阻 R (Ω)", "Resist R (Ω)")}</span>
              <input data-prop="resistance" type="number" step="0.2" min="0.05" value="${b.resistance.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("闭合回路组", "Circuit Loop")}</span>
              <select data-prop="circuitGroup">
                <option value="0" ${b.circuitGroup === 0 ? "selected" : ""}>${L("独立单杆/电容", "Single / Cap")}</option>
                <option value="1" ${b.circuitGroup === 1 ? "selected" : ""}>${L("双杆回路#1", "Dual Loop #1")}</option>
                <option value="2" ${b.circuitGroup === 2 ? "selected" : ""}>${L("双杆回路#2", "Dual Loop #2")}</option>
              </select>
            </label>
          </div>
          <div class="prop-grid-2" style="margin-top:5px">
            <label class="prop-field">
              <span>${L("串联电容 C (F，0=纯电阻)", "Capacitance C (F, 0=Resistor)")}</span>
              <input data-prop="capacitorC" type="number" step="0.05" min="0" value="${(b.capacitorC || 0).toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("电容初压 U₀ (V)", "Initial Voltage U₀ (V)")}</span>
              <input data-prop="capacitorVoltage" type="number" step="1" value="${(b.capacitorVoltage || 0).toFixed(1)}" />
            </label>
          </div>`
        : "";

      const opticsSubHtml =
        b.opticalMode === "glass"
          ? `
          <div class="prop-grid-2" style="margin-top:6px">
            <label class="prop-field">
              <span>${L("折射率 n₀ (589nm)", "Refractive Index n₀")}</span>
              <input data-prop="refractiveIndex" type="number" step="0.05" min="1.0" max="2.8" value="${b.refractiveIndex.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("柯西色散 Δn", "Cauchy Dispersion Δn")}</span>
              <input data-prop="dispersion" type="number" step="0.01" min="0" max="0.25" value="${b.dispersion.toFixed(3)}" />
            </label>
          </div>
          <div class="prop-grid-2" style="margin-top:5px">
            <label class="prop-field">
              <span>${L("透镜曲面形态", "Lens Surface Profile")}</span>
              <select data-prop="lensType">
                <option value="none" ${b.lensType === "none" ? "selected" : ""}>${L("平面棱镜/圆介质", "Flat Prism / Slab")}</option>
                <option value="biconvex" ${b.lensType === "biconvex" ? "selected" : ""}>${L("双凸会聚球面透镜", "Biconvex Converging")}</option>
                <option value="biconcave" ${b.lensType === "biconcave" ? "selected" : ""}>${L("双凹发散球面透镜", "Biconcave Diverging")}</option>
                <option value="planoconvex" ${b.lensType === "planoconvex" ? "selected" : ""}>${L("平凸球面透镜", "Plano-Convex")}</option>
              </select>
            </label>
            <label class="prop-field">
              <span>${L("球面曲率 R (m)", "Curvature R (m)")}</span>
              <input data-prop="lensRadius" type="number" step="0.2" min="0.5" value="${b.lensRadius.toFixed(2)}" ${b.lensType === "none" ? "disabled" : ""} />
            </label>
          </div>`
          : "";

      const waveSubHtml = b.waveEmitter
        ? `
          <div class="prop-grid-3" style="margin-top:6px">
            <label class="prop-field">
              <span>${L("波速 cw (m/s)", "Speed cw (m/s)")}</span>
              <input data-prop="waveSpeed" type="number" step="0.2" min="0.5" value="${b.waveSpeed.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("频率 fw (Hz)", "Freq fw (Hz)")}</span>
              <input data-prop="waveFreq" type="number" step="0.2" min="0.2" value="${b.waveFreq.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("初相 φ (°)", "Phase φ (°)")}</span>
              <input data-prop="wavePhaseDeg" type="number" step="30" value="${b.wavePhaseDeg.toFixed(0)}" />
            </label>
          </div>`
        : "";

      const forcesHtml = b.forces
        .map(
          (f, idx) => `
          <div class="force-item-card" data-fid="${f.id}">
            <div class="force-item-head">
              <span>⚡ ${L("载荷", "Load")} #${idx + 1}</span>
              <button class="mini-chip danger btn-del-force" data-fid="${f.id}" style="flex:0;padding:0 7px">${L("移除", "Remove")}</button>
            </div>
            <div class="prop-grid-2">
              <label class="prop-field">
                <span>${L("幅值 Fx (N)", "Amp Fx (N)")}</span>
                <input data-fprop="fx" data-fid="${f.id}" type="number" step="1" value="${f.fx.toFixed(2)}" />
              </label>
              <label class="prop-field">
                <span>${L("幅值 Fy (N)", "Amp Fy (N)")}</span>
                <input data-fprop="fy" data-fid="${f.id}" type="number" step="1" value="${f.fy.toFixed(2)}" />
              </label>
            </div>
            <div class="prop-grid-2" style="margin-top:5px">
              <label class="prop-field">
                <span>${L("波形模式", "Waveform")}</span>
                <select data-fprop="waveform" data-fid="${f.id}">
                  <option value="constant" ${f.waveform !== "sine" ? "selected" : ""}>${L("恒力 F₀", "Constant F₀")}</option>
                  <option value="sine" ${f.waveform === "sine" ? "selected" : ""}>${L("正弦 F₀cos(2πft)", "Harmonic F₀cos(2πft)")}</option>
                </select>
              </label>
              <label class="prop-field">
                <span>${L("参考系", "Frame")}</span>
                <select data-fprop="space" data-fid="${f.id}">
                  <option value="world" ${f.space === "world" ? "selected" : ""}>${L("世界恒向", "World Fixed")}</option>
                  <option value="local" ${f.space === "local" ? "selected" : ""}>${L("随体推力", "Body Follower")}</option>
                </select>
              </label>
            </div>
            ${
              f.waveform === "sine"
                ? `<div class="prop-grid-2" style="margin-top:5px">
                    <label class="prop-field">
                      <span>${L("激励频率 f (Hz)", "Drive Freq f (Hz)")}</span>
                      <input data-fprop="freq" data-fid="${f.id}" type="number" step="0.05" min="0.02" value="${(f.freq || 1).toFixed(3)}" />
                    </label>
                    <label class="prop-field">
                      <span>${L("初相 φ (°)", "Phase φ (°)")}</span>
                      <input data-fprop="phaseDeg" data-fid="${f.id}" type="number" step="15" value="${(f.phaseDeg || 0).toFixed(0)}" />
                    </label>
                  </div>`
                : ""
            }
            <div class="prop-grid-3" style="margin-top:5px">
              <label class="prop-field">
                <span>${L("偏心 rx(m)", "Offset rx(m)")}</span>
                <input data-fprop="rx" data-fid="${f.id}" type="number" step="0.05" value="${f.localAnchor.x.toFixed(2)}" />
              </label>
              <label class="prop-field">
                <span>${L("偏心 ry(m)", "Offset ry(m)")}</span>
                <input data-fprop="ry" data-fid="${f.id}" type="number" step="0.05" value="${f.localAnchor.y.toFixed(2)}" />
              </label>
              <label class="prop-field">
                <span>${L("时长(0=恒)", "Dur(0=∞)")}</span>
                <input data-fprop="duration" data-fid="${f.id}" type="number" step="0.2" min="0" value="${f.duration.toFixed(1)}" />
              </label>
            </div>
          </div>`
        )
        .join("");

      this.elInspectorContent.innerHTML = `
        <div class="prop-section">
          <label class="prop-field" style="margin-bottom:7px">
            <span>${L("对象名称", "Object Name")}</span>
            <input data-prop="name" type="text" value="${b.name}" />
          </label>
          <label class="prop-field">
            <span>${L("运动学类型", "Mobility Type")}</span>
            <select data-prop="type">
              <option value="dynamic" ${b.type === "dynamic" ? "selected" : ""}>${L("动态物体 (Dynamic)", "Dynamic Body")}</option>
              <option value="static" ${b.type === "static" ? "selected" : ""}>${L("固定基座 (Static)", "Static Base")}</option>
              <option value="kinematic" ${b.type === "kinematic" ? "selected" : ""}>${L("匀速机构 (Kinematic)", "Kinematic Mechanism")}</option>
            </select>
          </label>
          <div class="quick-chip-row">
            <button id="ins-dup" class="mini-chip">${L("复制 (Ctrl+D)", "Duplicate (Ctrl+D)")}</button>
            <button id="ins-del" class="mini-chip danger">${L("删除 (Del)", "Delete (Del)")}</button>
          </div>
        </div>

        <div class="prop-section">
          <div class="section-header">${L("空间位姿与几何参数", "Transform & Geometry")}</div>
          <div class="prop-grid-3">
            <label class="prop-field">
              <span>${L("质心 X (m)", "Pos X (m)")}</span>
              <input data-prop="x" type="number" step="0.1" value="${b.x.toFixed(3)}" />
            </label>
            <label class="prop-field">
              <span>${L("质心 Y (m)", "Pos Y (m)")}</span>
              <input data-prop="y" type="number" step="0.1" value="${b.y.toFixed(3)}" />
            </label>
            <label class="prop-field">
              <span>${L("倾角 θ (°)", "Angle θ (°)")}</span>
              <input data-prop="angleDeg" type="number" step="5" value="${deg}" />
            </label>
          </div>
          ${dimHtml}
        </div>

        <div class="prop-section">
          <div class="section-header">
            <span>${L("初速度 v₀ / 角速度 ω₀", "Initial Velocity v₀ / Spin ω₀")}</span>
            <button id="ins-zero-vel" class="mini-chip" style="flex:0;padding:0 7px">${L("清零", "Zero")}</button>
          </div>
          <div class="prop-grid-3">
            <label class="prop-field">
              <span>vx (m/s)</span>
              <input data-prop="vx" type="number" step="0.5" value="${b.vx.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>vy (m/s)</span>
              <input data-prop="vy" type="number" step="0.5" value="${b.vy.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>ω (rad/s)</span>
              <input data-prop="omega" type="number" step="0.5" value="${b.omega.toFixed(2)}" />
            </label>
          </div>
        </div>

        <div class="prop-section">
          <div class="section-header">
            <span>${L("外力 F · 电磁感应 · 电荷", "Forces · Induction · Charge")}</span>
            <button id="ins-add-force" class="mini-chip primary" style="flex:0;padding:0 8px">${L("+ 添加外力", "+ Add Force")}</button>
          </div>
          <div class="prop-grid-2">
            <label class="prop-field">
              <span>${L("外力矩 τ (N·m)", "Torque τ (N·m)")}</span>
              <input data-prop="appliedTorque" type="number" step="1" value="${b.appliedTorque.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("带电量 q (C)", "Charge q (C)")}</span>
              <input data-prop="charge" type="number" step="0.5" value="${b.charge.toFixed(2)}" />
            </label>
          </div>
          <label class="checkbox-row" style="margin-top:7px">
            <input data-prop="isConductor" type="checkbox" ${b.isConductor ? "checked" : ""} />
            <span>${L("设为切割磁感线导体棒 (BLv 安培力)", "Flux-Cutting Conducting Rod (BLv Ampere Force)")}</span>
          </label>
          ${conductorSubHtml}
          <div id="ins-force-list">${forcesHtml}</div>
        </div>

        <div class="prop-section">
          <div class="section-header">${L("材质、质量惯量与摩擦碰撞", "Material, Mass & Contact Physics")}</div>
          <div class="prop-grid-2">
            <label class="prop-field">
              <span>${L("材质预设", "Material Preset")}</span>
              <select data-prop="material">${matOptions}</select>
            </label>
            <label class="prop-field">
              <span>${L("质量 m (kg)", "Mass m (kg)")}</span>
              <input data-prop="mass" type="number" step="0.5" min="0.02" value="${b.mass.toFixed(2)}" />
            </label>
          </div>
          <div class="prop-grid-3" style="margin-top:7px">
            <label class="prop-field">
              <span>${L("静摩擦 μs", "Static μs")}</span>
              <input data-prop="muStatic" type="number" step="0.05" min="0" max="2" value="${b.muStatic.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("动摩擦 μk", "Kinetic μk")}</span>
              <input data-prop="muDynamic" type="number" step="0.05" min="0" max="2" value="${b.muDynamic.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("恢复系数 e", "Restitution e")}</span>
              <input data-prop="restitution" type="number" step="0.05" min="0" max="1" value="${b.restitution.toFixed(2)}" />
            </label>
          </div>
          <label class="checkbox-row" style="margin-top:7px">
            <input data-prop="lockRotation" type="checkbox" ${b.lockRotation ? "checked" : ""} />
            <span>${L("锁定自转 (纯平动质点模型 I = ∞)", "Lock Rotation (Pure Translation I = ∞)")}</span>
          </label>
          <label class="checkbox-row" style="margin-top:5px">
            <input data-prop="stickOnHit" type="checkbox" ${b.stickOnHit ? "checked" : ""} />
            <span>${L("碰撞后自动固接 (完全非弹性碰撞 / 冲击摆)", "Auto-Weld on Impact (Inelastic Capture)")}</span>
          </label>
        </div>

        <div class="prop-section">
          <div class="section-header">${L("光学折射 · 机械波源 · 流体升阻", "Optics · Wave Emitter · Aerodynamics")}</div>
          <label class="prop-field">
            <span>${L("几何光学角色", "Optical Medium Role")}</span>
            <select data-prop="opticalMode">
              <option value="none" ${b.opticalMode === "none" ? "selected" : ""}>${L("无光学作用 (透射不遮挡)", "Transparent to Rays (No Effect)")}</option>
              <option value="glass" ${b.opticalMode === "glass" ? "selected" : ""}>${L("透明折射/色散介质 (斯涅尔/全反射)", "Refractive / Dispersive Glass (Snell / TIR)")}</option>
              <option value="mirror" ${b.opticalMode === "mirror" ? "selected" : ""}>${L("理想镜面反射体 (平面镜/凹面镜)", "Ideal Specular Mirror")}</option>
              <option value="absorber" ${b.opticalMode === "absorber" ? "selected" : ""}>${L("吸光光阑/接收屏", "Opaque Baffle / Detector Screen")}</option>
            </select>
          </label>
          ${opticsSubHtml}
          <label class="checkbox-row" style="margin-top:8px">
            <input data-prop="waveEmitter" type="checkbox" ${b.waveEmitter ? "checked" : ""} />
            <span>${L("启用相干声波/相位波前发射 (多普勒/马赫锥/干涉)", "Emit Coherent Acoustic / Phase Wavefronts")}</span>
          </label>
          ${waveSubHtml}
          <div class="prop-grid-2" style="margin-top:8px">
            <label class="prop-field">
              <span>${L("马格努斯升力 kM", "Magnus Lift kM")}</span>
              <input data-prop="magnusCoeff" type="number" step="0.05" value="${(b.magnusCoeff || 0).toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("二次空气阻力 cd", "Quadratic Drag cd")}</span>
              <input data-prop="quadDrag" type="number" step="0.02" min="0" value="${(b.quadDrag || 0).toFixed(2)}" />
            </label>
          </div>
        </div>

        <div class="prop-section">
          <div class="section-header">${L("实时动力学与电磁监测", "Live Dynamics & EM Telemetry")}</div>
          <div class="telemetry-kv" id="live-telemetry-box"></div>
        </div>
      `;

      this.updateLiveTelemetryDOM();

      this.elInspectorContent.querySelectorAll("[data-prop]").forEach((el) => {
        el.addEventListener("change", () => {
          if (this.playing) this.rewindToEdit();
          this.pushUndo();
          const prop = el.getAttribute("data-prop");
          const val = el.value;

          if (prop === "name") b.name = val || b.name;
          else if (prop === "type") {
            b.type = val;
            b.rebuildGeometry();
          } else if (prop === "x") b.x = parseFloat(val) || 0;
          else if (prop === "y") b.y = parseFloat(val) || 0;
          else if (prop === "angleDeg") b.angle = ((parseFloat(val) || 0) * Math.PI) / 180;
          else if (prop === "width") {
            b.width = Math.max(0.08, parseFloat(val) || 1);
            b.rebuildGeometry();
          } else if (prop === "height") {
            b.height = Math.max(0.08, parseFloat(val) || 1);
            b.rebuildGeometry();
          } else if (prop === "beltSpeed") {
            b.beltSpeed = parseFloat(val) || 0;
          } else if (prop === "beltAccel") {
            b.beltAccel = parseFloat(val) || 0;
          } else if (prop === "radius") {
            b.radius = Math.max(0.05, parseFloat(val) || 0.4);
            b.rebuildGeometry();
          } else if (prop === "hollow") {
            b.hollow = val === "true";
            b.rebuildGeometry();
          } else if (prop === "shapeSwitch") {
            b.shape = val;
            b.lockRotation = val === "particle";
            if (val === "circle" && b.radius < 0.2) b.radius = 0.38;
            b.rebuildGeometry();
          } else if (prop === "arcStartDeg") {
            b.arcStart = ((parseFloat(val) || 0) * Math.PI) / 180;
            b.rebuildGeometry();
          } else if (prop === "arcSweepDeg") {
            b.arcSweep = (Vec2.clamp(parseFloat(val) || 180, 15, 360) * Math.PI) / 180;
            b.rebuildGeometry();
          } else if (prop === "polyMode") {
            if (val === "wedge") {
              b.shape = "wedge";
            } else {
              b.shape = "polygon";
              b.sides = parseInt(val, 10) || 6;
              b.rawPoly = null;
              if (b.radius < 0.25) b.radius = Math.max(0.45, b.width * 0.5);
            }
            b.rebuildGeometry();
          } else if (prop === "flipX") {
            b.flipX = val === "true";
            b.rebuildGeometry();
          } else if (prop === "lockRotation") {
            b.lockRotation = el.checked;
            b.updateMassProperties();
          } else if (prop === "stickOnHit") {
            b.stickOnHit = el.checked;
          } else if (prop === "isConductor") {
            b.isConductor = el.checked;
          } else if (prop === "conductorLength") {
            b.conductorLength = Math.max(0.05, parseFloat(val) || 1.5);
          } else if (prop === "resistance") {
            b.resistance = Math.max(0.02, parseFloat(val) || 1.0);
          } else if (prop === "circuitGroup") {
            b.circuitGroup = parseInt(val, 10) || 0;
          } else if (prop === "capacitorC") {
            b.capacitorC = Math.max(0, parseFloat(val) || 0);
          } else if (prop === "capacitorVoltage") {
            b.capacitorVoltage = parseFloat(val) || 0;
            b.capU = b.capacitorVoltage;
          } else if (prop === "opticalMode") {
            b.opticalMode = val;
          } else if (prop === "refractiveIndex") {
            b.refractiveIndex = Vec2.clamp(parseFloat(val) || 1.52, 1.0, 2.8);
          } else if (prop === "dispersion") {
            b.dispersion = Vec2.clamp(parseFloat(val) || 0, 0, 0.3);
          } else if (prop === "lensType") {
            b.lensType = val;
          } else if (prop === "lensRadius") {
            b.lensRadius = Math.max(0.5, parseFloat(val) || 2.5);
          } else if (prop === "waveEmitter") {
            b.waveEmitter = el.checked;
            b.waveFronts = [];
            b.nextWaveEmitTime = this.world.time;
          } else if (prop === "waveSpeed") {
            b.waveSpeed = Math.max(0.4, parseFloat(val) || 3.0);
          } else if (prop === "waveFreq") {
            b.waveFreq = Math.max(0.2, parseFloat(val) || 2.0);
          } else if (prop === "wavePhaseDeg") {
            b.wavePhaseDeg = parseFloat(val) || 0;
          } else if (prop === "magnusCoeff") {
            b.magnusCoeff = parseFloat(val) || 0;
          } else if (prop === "quadDrag") {
            b.quadDrag = Math.max(0, parseFloat(val) || 0);
          } else if (prop === "vx") b.vx = parseFloat(val) || 0;
          else if (prop === "vy") b.vy = parseFloat(val) || 0;
          else if (prop === "omega") b.omega = parseFloat(val) || 0;
          else if (prop === "appliedTorque") b.appliedTorque = parseFloat(val) || 0;
          else if (prop === "charge") b.charge = parseFloat(val) || 0;
          else if (prop === "material") b.applyMaterialPreset(val);
          else if (prop === "mass") {
            b.customMass = true;
            b.mass = Math.max(0.02, parseFloat(val) || 1);
            b.updateMassProperties();
          } else if (prop === "muStatic") {
            b.muStatic = Math.max(0, parseFloat(val) || 0);
          } else if (prop === "muDynamic") {
            b.muDynamic = Math.max(0, parseFloat(val) || 0);
          } else if (prop === "restitution") {
            b.restitution = Vec2.clamp(parseFloat(val) || 0, 0, 1);
          }

          b.updateWorldTransform();
          this.commitEditChange();
          this.rebuildInspector();
        });
      });

      this.elInspectorContent.querySelectorAll("[data-fprop]").forEach((el) => {
        el.addEventListener("change", () => {
          if (this.playing) this.rewindToEdit();
          const fid = parseInt(el.getAttribute("data-fid"), 10);
          const f = b.forces.find((item) => item.id === fid);
          if (!f) return;
          const fp = el.getAttribute("data-fprop");
          if (fp === "fx") f.fx = parseFloat(el.value) || 0;
          else if (fp === "fy") f.fy = parseFloat(el.value) || 0;
          else if (fp === "rx") f.localAnchor.x = parseFloat(el.value) || 0;
          else if (fp === "ry") f.localAnchor.y = parseFloat(el.value) || 0;
          else if (fp === "duration") f.duration = Math.max(0, parseFloat(el.value) || 0);
          else if (fp === "space") f.space = el.value;
          else if (fp === "waveform") f.waveform = el.value;
          else if (fp === "freq") f.freq = Math.max(0.02, parseFloat(el.value) || 1);
          else if (fp === "phaseDeg") f.phaseDeg = parseFloat(el.value) || 0;
          this.commitEditChange();
          this.rebuildInspector();
        });
      });

      this.elInspectorContent.querySelectorAll(".btn-del-force").forEach((btn) => {
        btn.addEventListener("click", () => {
          if (this.playing) this.rewindToEdit();
          this.pushUndo();
          const fid = parseInt(btn.getAttribute("data-fid"), 10);
          b.forces = b.forces.filter((item) => item.id !== fid);
          this.commitEditChange();
          this.rebuildInspector();
        });
      });

      document.getElementById("ins-add-force")?.addEventListener("click", () => {
        if (this.playing) this.rewindToEdit();
        this.pushUndo();
        b.addForce({ fx: 20, fy: 0, localAnchor: { x: 0, y: 0 }, space: "world" });
        this.commitEditChange();
        this.rebuildInspector();
      });

      document.getElementById("ins-zero-vel")?.addEventListener("click", () => {
        if (this.playing) this.rewindToEdit();
        b.vx = 0;
        b.vy = 0;
        b.omega = 0;
        this.commitEditChange();
        this.rebuildInspector();
      });

      document.getElementById("ins-dup")?.addEventListener("click", () =>
        this.duplicateSelected()
      );
      document.getElementById("ins-del")?.addEventListener("click", () =>
        this.deleteSelected()
      );
    }

    renderConstraintInspector(c) {
      let specificHtml = "";
      if (c.kind === "spring") {
        specificHtml = `
          <div class="prop-grid-3">
            <label class="prop-field">
              <span>${L("劲度 k (N/m)", "Stiffness k (N/m)")}</span>
              <input data-cprop="stiffness" type="number" step="5" min="0.5" value="${c.stiffness.toFixed(1)}" />
            </label>
            <label class="prop-field">
              <span>${L("原长 L₀ (m)", "Rest Len L₀ (m)")}</span>
              <input data-cprop="restLength" type="number" step="0.1" min="0.05" value="${c.restLength.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("阻尼 c (N·s/m)", "Damping c")}</span>
              <input data-cprop="damping" type="number" step="0.1" min="0" value="${c.damping.toFixed(2)}" />
            </label>
          </div>`;
      } else if (c.kind === "pin") {
        specificHtml = `
          <div class="prop-grid-2" style="margin-bottom:8px">
            <label class="prop-field">
              <span>${L("扭簧劲度 kθ (N·m/rad)", "Torsion kθ (N·m/rad)")}</span>
              <input data-cprop="torsionStiffness" type="number" step="5" min="0" value="${(c.torsionStiffness || 0).toFixed(1)}" />
            </label>
            <label class="prop-field">
              <span>${L("扭转阻尼 cθ", "Torsion Damp cθ")}</span>
              <input data-cprop="torsionDamping" type="number" step="0.1" min="0" value="${(c.torsionDamping || 0).toFixed(2)}" />
            </label>
          </div>
          <label class="checkbox-row" style="margin-bottom:6px">
            <input data-cprop="motorEnabled" type="checkbox" ${c.motorEnabled ? "checked" : ""} />
            <span>${L("启用旋转伺服驱动电机", "Enable Rotary Servo Motor")}</span>
          </label>
          <div class="prop-grid-2">
            <label class="prop-field">
              <span>${L("电机角速度 ω", "Motor ω (rad/s)")}</span>
              <input data-cprop="motorSpeed" type="number" step="0.5" value="${c.motorSpeed.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("最大扭矩 τmax", "Max Torque τmax")}</span>
              <input data-cprop="maxMotorTorque" type="number" step="10" min="1" value="${c.maxMotorTorque.toFixed(0)}" />
            </label>
          </div>`;
      } else if (c.kind === "prismatic") {
        const angDeg = Math.round(
          (Math.atan2(c.localAxisA.y, c.localAxisA.x) * 180) / Math.PI
        );
        specificHtml = `
          <div class="prop-grid-2" style="margin-bottom:7px">
            <label class="prop-field">
              <span>${L("导轨倾角 (°)", "Guide Angle (°)")}</span>
              <input data-cprop="axisAngleDeg" type="number" step="5" value="${angDeg}" />
            </label>
            <label class="prop-field">
              <span>${L("副类型", "Joint DOF")}</span>
              <select data-cprop="lockRotation">
                <option value="true" ${c.lockRotation ? "selected" : ""}>${L("棱柱移动副 (锁角)", "Prismatic Slider (Lock θ)")}</option>
                <option value="false" ${!c.lockRotation ? "selected" : ""}>${L("圆柱销槽副 (自由转)", "Pin-in-Slot (Free θ)")}</option>
              </select>
            </label>
          </div>
          <label class="checkbox-row" style="margin-bottom:6px">
            <input data-cprop="motorEnabled" type="checkbox" ${c.motorEnabled ? "checked" : ""} />
            <span>${L("启用直线推杆电机", "Enable Linear Actuator Motor")}</span>
          </label>
          <div class="prop-grid-2">
            <label class="prop-field">
              <span>${L("推速 v (m/s)", "Speed v (m/s)")}</span>
              <input data-cprop="motorSpeed" type="number" step="0.5" value="${c.motorSpeed.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("最大推力 Fmax", "Max Force Fmax")}</span>
              <input data-cprop="maxMotorForce" type="number" step="10" value="${c.maxMotorForce.toFixed(0)}" />
            </label>
          </div>`;
      } else if (c.kind === "weld") {
        specificHtml = `
          <label class="prop-field">
            <span>${L("断裂极限内力 Fmax (N，0 = 永不断裂)", "Fracture Limit Fmax (N, 0 = Unbreakable)")}</span>
            <input data-cprop="breakForce" type="number" step="20" min="0" value="${(c.breakForce || 0).toFixed(0)}" />
          </label>`;
      } else if (c.kind === "gear") {
        specificHtml = `
          <label class="prop-field">
            <span>${L("齿轮传动比 η (ω₁ + η·ω₂ = 0)", "Gear Ratio η (ω₁ + η·ω₂ = 0)")}</span>
            <input data-cprop="ratio" type="number" step="0.25" value="${c.ratio.toFixed(2)}" />
          </label>`;
      } else if (c.kind === "rod") {
        specificHtml = `
          <div class="prop-grid-2">
            <label class="prop-field">
              <span>${L("长度 L (m)", "Length L (m)")}</span>
              <input data-cprop="length" type="number" step="0.1" min="0.05" value="${c.length.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("杆件模式", "Member Mode")}</span>
              <select data-cprop="ropeOnly">
                <option value="false" ${!c.ropeOnly ? "selected" : ""}>${L("双向刚性连杆", "Rigid Bilateral Rod")}</option>
                <option value="true" ${c.ropeOnly ? "selected" : ""}>${L("单向张力柔索", "Unilateral Slack Rope")}</option>
              </select>
            </label>
          </div>`;
      } else if (c.kind === "pulley") {
        specificHtml = `
          <div class="prop-grid-2">
            <label class="prop-field">
              <span>${L("总绳长 Ltot (m)", "Total Rope Ltot (m)")}</span>
              <input data-cprop="totalLength" type="number" step="0.1" min="0.5" value="${c.totalLength.toFixed(2)}" />
            </label>
            <label class="prop-field">
              <span>${L("滑轮比 η", "Pulley Ratio η")}</span>
              <input data-cprop="ratio" type="number" step="0.25" min="0.25" value="${c.ratio.toFixed(2)}" />
            </label>
          </div>`;
      }

      this.elInspectorContent.innerHTML = `
        <div class="prop-section">
          <div class="section-header">${L("运动副与约束属性", "Joint & Constraint")} (${c.kind.toUpperCase()})</div>
          <label class="prop-field" style="margin-bottom:8px">
            <span>${L("约束名称", "Joint Name")}</span>
            <input data-cprop="name" type="text" value="${c.name}" />
          </label>
          ${specificHtml}
          <label class="checkbox-row" style="margin-top:9px">
            <input data-cprop="collideConnected" type="checkbox" ${c.collideConnected ? "checked" : ""} />
            <span>${L("允许被连接两刚体互相碰撞", "Allow Connected Bodies to Collide")}</span>
          </label>
          <div class="quick-chip-row" style="margin-top:10px">
            <button id="ins-del-c" class="mini-chip danger">${L("删除此约束 (Del)", "Delete Joint (Del)")}</button>
          </div>
        </div>
        <div class="prop-section">
          <div class="section-header">${L("约束内力实时监测", "Live Joint Reaction Telemetry")}</div>
          <div class="telemetry-kv" id="live-telemetry-box"></div>
        </div>
      `;

      this.updateLiveTelemetryDOM();

      this.elInspectorContent.querySelectorAll("[data-cprop]").forEach((el) => {
        el.addEventListener("change", () => {
          if (this.playing) this.rewindToEdit();
          const p = el.getAttribute("data-cprop");
          if (p === "name") c.name = el.value || c.name;
          else if (p === "stiffness") c.stiffness = Math.max(0.5, parseFloat(el.value) || 20);
          else if (p === "restLength") c.restLength = Math.max(0.05, parseFloat(el.value) || 1);
          else if (p === "damping") c.damping = Math.max(0, parseFloat(el.value) || 0);
          else if (p === "torsionStiffness")
            c.torsionStiffness = Math.max(0, parseFloat(el.value) || 0);
          else if (p === "torsionDamping")
            c.torsionDamping = Math.max(0, parseFloat(el.value) || 0);
          else if (p === "motorEnabled") c.motorEnabled = el.checked;
          else if (p === "motorSpeed") c.motorSpeed = parseFloat(el.value) || 0;
          else if (p === "maxMotorTorque")
            c.maxMotorTorque = Math.max(1, parseFloat(el.value) || 50);
          else if (p === "maxMotorForce")
            c.maxMotorForce = Math.max(1, parseFloat(el.value) || 80);
          else if (p === "axisAngleDeg") {
            const rad = ((parseFloat(el.value) || 0) * Math.PI) / 180;
            c.localAxisA = { x: Math.cos(rad), y: Math.sin(rad) };
          } else if (p === "lockRotation") c.lockRotation = el.value === "true";
          else if (p === "breakForce") c.breakForce = Math.max(0, parseFloat(el.value) || 0);
          else if (p === "length") c.length = Math.max(0.05, parseFloat(el.value) || 1);
          else if (p === "ropeOnly") c.ropeOnly = el.value === "true";
          else if (p === "totalLength")
            c.totalLength = Math.max(0.3, parseFloat(el.value) || 4);
          else if (p === "ratio") c.ratio = parseFloat(el.value) || 1;
          else if (p === "collideConnected") c.collideConnected = el.checked;

          this.commitEditChange();
          this.rebuildInspector();
        });
      });

      document.getElementById("ins-del-c")?.addEventListener("click", () =>
        this.deleteSelected()
      );
    }

    updateLiveTelemetryDOM() {
      const box = document.getElementById("live-telemetry-box");
      if (!box || !this.selection) return;
      const p = Physika.I18n ? Number(Physika.I18n.settings.precision) || 3 : 3;

      if (this.selection.kind === "body") {
        const b = this.world.getBodyById(this.selection.id);
        if (!b) return;
        const spd = Math.hypot(b.vx, b.vy);
        const acc = Math.hypot(b.ax, b.ay);
        let extraRows = "";
        if (b.relativeSlipDist > 0.0005) {
          extraRows += `<span>${L("皮带相对划痕 Δs", "Belt Slip Scratch Δs")}</span><span>${b.relativeSlipDist.toFixed(p)} m</span>`;
        }
        if (b.isConductor) {
          if (b.capacitorC > 0) {
            extraRows += `<span>${L("电容实时电压 Uc", "Cap Voltage Uc")}</span><span>${b.capU.toFixed(p)} V</span>`;
          }
          extraRows += `
            <span>${L("感应电流 I", "Induced Current I")}</span><span>${b.inducedCurrent.toFixed(p)} A</span>
            <span>${L("安培力 |FA|", "Ampere Force |FA|")}</span><span>${b.ampereForceMag.toFixed(p)} N</span>
          `;
        }
        box.innerHTML = `
          <span>${L("瞬时坐标 (x, y)", "Position (x, y)")}</span><span>(${b.x.toFixed(p)}, ${b.y.toFixed(p)}) m</span>
          <span>${L("合速率 |v|", "Speed |v|")}</span><span>${spd.toFixed(p)} m/s</span>
          <span>${L("速度 (vx, vy)", "Velocity (vx, vy)")}</span><span>(${b.vx.toFixed(p)}, ${b.vy.toFixed(p)}) m/s</span>
          <span>${L("合加速度 |a|", "Acceleration |a|")}</span><span>${acc.toFixed(p)} m/s²</span>
          <span>${L("动能 Ek", "Kinetic Energy Ek")}</span><span>${b.kineticEnergy().toFixed(p)} J</span>
          <span>${L("支持力 N / 摩擦 f", "Normal N / Friction f")}</span><span>${b.contactNormalMag.toFixed(p)} / ${b.contactFrictionMag.toFixed(p)} N</span>
          ${extraRows}
        `;
      } else if (this.selection.kind === "constraint") {
        const c = this.world.getConstraintById(this.selection.id);
        if (!c) return;
        if (c.kind === "spring") {
          box.innerHTML = `
            <span>${L("当前长度 L", "Current Length L")}</span><span>${c.currentLength.toFixed(p)} m</span>
            <span>${L("形变量 Δx", "Extension Δx")}</span><span>${(c.currentLength - c.restLength).toFixed(p)} m</span>
            <span>${L("弹簧弹力 Fs", "Spring Force Fs")}</span><span>${c.springForce.toFixed(p)} N</span>
            <span>${L("弹性势能 Es", "Elastic Energy Es")}</span><span>${c.potentialEnergy(this.world).toFixed(p)} J</span>
          `;
        } else if (c.kind === "pulley") {
          box.innerHTML = `<span>${L("绳索张力 T", "Rope Tension T")}</span><span>${c.tension.toFixed(p)} N</span>`;
        } else if (c.kind === "rod") {
          box.innerHTML = `<span>${L("杆/索内力 T", "Member Force T")}</span><span>${c.tensionForce.toFixed(p)} N</span>`;
        } else if (c.kind === "pin") {
          box.innerHTML = `
            <span>${L("铰链支反力 R", "Pivot Reaction R")}</span><span>${c.reactionForce.toFixed(p)} N</span>
            <span>${L("扭簧势能 Es,θ", "Torsion Energy Es,θ")}</span><span>${c.potentialEnergy(this.world).toFixed(p)} J</span>
          `;
        } else if (c.kind === "prismatic") {
          box.innerHTML = `<span>${L("导轨侧向支持力 N", "Guide Normal N")}</span><span>${c.normalForce.toFixed(p)} N</span>`;
        } else if (c.kind === "weld") {
          box.innerHTML = `
            <span>${L("焊缝状态", "Weld Status")}</span><span>${c.broken ? L("已断裂", "Fractured") : L("完好固联", "Intact")}</span>
            <span>${L("承受内力 R", "Internal Force R")}</span><span>${c.reactionForce.toFixed(p)} N</span>
          `;
        } else if (c.kind === "gear") {
          box.innerHTML = `<span>${L("啮合传递力矩 τ", "Transmitted Torque τ")}</span><span>${c.transmittedTorque.toFixed(p)} N·m</span>`;
        }
      }
    }

    updateTimelineUI() {
      const len = this.world.history.length;
      const maxIdx = Math.max(0, len - 1);
      this.elTimelineSlider.max = String(maxIdx);
      if (this.scrubIndex === null) {
        this.elTimelineSlider.value = String(maxIdx);
      }
      const p = Physika.I18n ? Number(Physika.I18n.settings.precision) || 3 : 3;
      this.elTimeCurrent.textContent = `t = ${this.world.time.toFixed(p)} s`;
      const maxT = len > 0 ? this.world.history[maxIdx].time : 0;
      this.elTimeMax.textContent = `${maxT.toFixed(2)} s`;

      if (this.elStatConservation) {
        const energies = this.world.computeEnergies();
        const mom = this.world.computeMomentum();
        if (energies.thermal > 0.01) {
          this.elStatConservation.textContent = `Ek+Ep ${energies.mechanical.toFixed(1)}J · ${L("热Q", "Q")} ${energies.thermal.toFixed(1)}J · P(${mom.px.toFixed(1)}, ${mom.py.toFixed(1)})`;
        } else {
          const e0 = this.world.initialEnergy;
          const relErr =
            Math.abs(e0) > 1e-6
              ? (Math.abs(energies.mechanical - e0) / Math.abs(e0)) * 100
              : 0;
          this.elStatConservation.textContent = `ΔE ${relErr.toFixed(p)}% · P(${mom.px.toFixed(1)}, ${mom.py.toFixed(1)})`;
        }
      }
    }

    showToast(msg) {
      this.elToast.textContent = msg;
      this.elToast.classList.add("visible");
      if (this.toastTimer) clearTimeout(this.toastTimer);
      this.toastTimer = setTimeout(() => {
        this.elToast.classList.remove("visible");
      }, 2200);
    }

    applyImportedProjectJSON(rawText, fileName = "") {
      try {
        const data = JSON.parse(rawText);
        this.setPlaying(false);
        this.world.loadSceneData(data, true);
        Physika.I18n?.translateWorldEntities(this.world);
        this.selection = null;
        this.syncWorldSettingsUI();
        this.rebuildInspector();
        this.refreshOutliner();
        this.updateTimelineUI();
        if (fileName && window.desktopAPI?.setWindowTitle) {
          window.desktopAPI.setWindowTitle(`Physics Origin — ${fileName}`);
        }
        this.showToast(
          fileName
            ? `${L("已打开工程：", "Opened project: ")}${fileName}`
            : L("工程模型导入成功", "Project imported successfully")
        );
      } catch (_) {
        this.showToast(L("工程文件格式无效", "Invalid project file format"));
      }
    }

    async saveProjectFile(saveAs = false) {
      if (!window.desktopAPI?.saveProject) return;
      const payload = {
        app: "Physics Origin",
        ...this.world.serializeScene(),
      };
      const json = JSON.stringify(payload, null, 2);
      const res = await window.desktopAPI.saveProject({
        content: json,
        filePath: saveAs ? null : this.currentProjectPath,
        suggestedName: `${this.elTemplateSelect.value || "scene"}.phso`,
      });
      if (res && res.ok) {
        this.currentProjectPath = res.filePath;
        window.desktopAPI.setWindowTitle?.(`Physics Origin — ${res.fileName}`);
        this.showToast(`${L("工程已保存：", "Project saved: ")}${res.fileName}`);
      } else if (res && res.error) {
        this.showToast(`${L("保存失败：", "Save failed: ")}${res.error}`);
      }
    }

    async openProjectFile() {
      if (!window.desktopAPI?.openProject) return;
      const res = await window.desktopAPI.openProject();
      if (res && res.ok) {
        this.currentProjectPath = res.filePath;
        this.applyImportedProjectJSON(res.content, res.fileName);
      } else if (res && res.error) {
        this.showToast(`${L("读取失败：", "Open failed: ")}${res.error}`);
      }
    }

    async saveViewportSnapshot() {
      if (!window.desktopAPI?.saveSnapshotPNG) return;
      const dataUrl = this.canvas.toDataURL("image/png");
      const res = await window.desktopAPI.saveSnapshotPNG({
        dataUrl,
        suggestedName: `Physics-Origin-${this.elTemplateSelect.value || "snapshot"}.png`,
      });
      if (res && res.ok) {
        this.showToast(`${L("高清截图已保存：", "Snapshot saved: ")}${res.fileName}`);
      }
    }

    loop(nowMs) {
      const rawDt = Math.min(0.025, Math.max(0.001, (nowMs - this.lastFrameMs) / 1000));
      this.lastFrameMs = nowMs;

      if (this.playing) {
        if (this.dragAction?.kind === "live-tug") {
          const b = this.dragAction.body;
          const anchorW = b.localToWorld(this.dragAction.localAnchor);
          const dx = this.dragAction.targetW.x - anchorW.x;
          const dy = this.dragAction.targetW.y - anchorW.y;
          const kPull = b.mass * 28;
          b.vx += (kPull * dx - b.mass * 4 * b.vx) * b.invMass * rawDt;
          b.vy += (kPull * dy - b.mass * 4 * b.vy) * b.invMass * rawDt;
        }

        this.world.step(rawDt * this.timeScale);
        this.updateTimelineUI();
        this.updateLiveTelemetryDOM();
      }

      this.renderer.render(this.world, {
        playing: this.playing || this.world.time > 0,
        activeTool: this.activeTool,
        selection: this.selection,
        hoverBodyId: this.hoverBodyId,
        ghost: this.ghost,
      });

      if (!this.elOscCard.classList.contains("hidden")) {
        this.osc.render(
          this.world,
          this.selection?.kind === "body" ? this.selection.id : null,
          this.renderer.theme === "obsidian",
          this.scrubIndex
        );
      }

      requestAnimationFrame((ts) => this.loop(ts));
    }
  }

  window.addEventListener("DOMContentLoaded", () => {
    Physika.app = new StudioApp();
  });
})();
