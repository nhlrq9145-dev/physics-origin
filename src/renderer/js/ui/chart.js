(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});

  class TelemetryOscilloscope {
    constructor(canvas, readoutEl, legendEl) {
      this.canvas = canvas;
      this.ctx = canvas.getContext("2d");
      this.readoutEl = readoutEl;
      this.legendEl = legendEl;
      this.mode = "energy"; // 'energy' | 'momentum' | 'kinematics'
    }

    setMode(mode) {
      this.mode = mode;
      if (!this.legendEl) return;
      const L = (zh, en) => (Physika.I18n ? Physika.I18n.L(zh, en) : zh);
      if (mode === "energy") {
        this.legendEl.innerHTML = `
          <span><i style="background:#38d9f5"></i>${L("动能 Ek", "Kinetic Ek")}</span>
          <span><i style="background:#f5ae52"></i>${L("势能 Ep", "Potential Ep")}</span>
          <span><i style="background:#a78bfa"></i>${L("弹性 Es", "Elastic Es")}</span>
          <span><i style="background:#fb7185"></i>${L("耗散 Q", "Heat Q")}</span>
          <span><i style="background:var(--text-main)"></i>${L("总机械能 E", "Mechanical E")}</span>
        `;
      } else if (mode === "momentum") {
        this.legendEl.innerHTML = `
          <span><i style="background:#38d9f5"></i>${L("水平动量 Px", "Px")}</span>
          <span><i style="background:#34d399"></i>${L("竖直动量 Py", "Py")}</span>
          <span><i style="background:var(--text-main)"></i>${L("合动量 |P|", "|P|")}</span>
          <span><i style="background:#f5ae52"></i>${L("总角动量 Lz", "Angular Lz")}</span>
        `;
      } else {
        this.legendEl.innerHTML = `
          <span><i style="background:#38d9f5"></i>${L("速率 |v| (m/s)", "Speed |v| (m/s)")}</span>
          <span><i style="background:#34d399"></i>vy (m/s)</span>
          <span><i style="background:#f5ae52"></i>${L("角速度 ω (rad/s)", "ω (rad/s)")}</span>
          <span><i style="background:#fb7185"></i>${L("高度 y (m)", "Height y (m)")}</span>
        `;
      }
    }

    render(world, selectedBodyId, isDark, scrubIdx = null) {
      const ctx = this.ctx;
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const rect = this.canvas.getBoundingClientRect();
      if (rect.width < 10) return;

      const pw = Math.floor(rect.width * dpr);
      const ph = Math.floor(rect.height * dpr);
      if (this.canvas.width !== pw || this.canvas.height !== ph) {
        this.canvas.width = pw;
        this.canvas.height = ph;
      }
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

      const w = rect.width;
      const h = rect.height;
      ctx.clearRect(0, 0, w, h);

      ctx.strokeStyle = isDark
        ? "rgba(148, 168, 200, 0.1)"
        : "rgba(30, 58, 95, 0.1)";
      ctx.lineWidth = 1;
      ctx.beginPath();
      for (let i = 1; i <= 3; i++) {
        const y = (h * i) / 4;
        ctx.moveTo(0, y);
        ctx.lineTo(w, y);
      }
      ctx.stroke();

      const hist = world.history;
      if (!hist || hist.length === 0) return;

      const endLimit =
        scrubIdx !== null ? Math.min(hist.length, scrubIdx + 1) : hist.length;
      const maxSamples = 360;
      const startIdx = Math.max(0, endLimit - maxSamples);
      const slice = hist.slice(startIdx, Math.max(startIdx + 1, endLimit));
      const count = slice.length;

      if (count < 2) {
        if (this.readoutEl) {
          if (this.mode === "momentum") {
            const m = slice[0]?.momentum || world.computeMomentum();
            this.readoutEl.textContent = `Px ${m.px.toFixed(1)} · Py ${m.py.toFixed(1)}`;
          } else {
            const curE = slice[0]?.energies || world.computeEnergies();
            this.readoutEl.textContent = `E = ${curE.mechanical.toFixed(1)} J`;
          }
        }
        return;
      }

      if (this.mode === "energy") {
        let minV = 0;
        let maxV = 1;
        for (const f of slice) {
          const e = f.energies;
          minV = Math.min(minV, e.ep, e.mechanical);
          maxV = Math.max(maxV, e.ek, e.ep, e.es, e.total, e.mechanical);
        }
        const span = Math.max(1e-3, (maxV - minV) * 1.12);

        const plotSeries = (getter, color, width = 1.5, dashed = false) => {
          ctx.save();
          ctx.strokeStyle = color;
          ctx.lineWidth = width;
          if (dashed) ctx.setLineDash([4, 3]);
          ctx.beginPath();
          for (let i = 0; i < count; i++) {
            const val = getter(slice[i].energies);
            const x = (i / (count - 1)) * (w - 8) + 4;
            const y = h - 6 - ((val - minV) / span) * (h - 12);
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.stroke();
          ctx.restore();
        };

        plotSeries((e) => e.ek, "#38d9f5", 1.5);
        plotSeries((e) => e.ep, "#f5ae52", 1.5);
        plotSeries((e) => e.es, "#a78bfa", 1.4);
        plotSeries((e) => e.thermal, "#fb7185", 1.2);
        plotSeries((e) => e.mechanical, isDark ? "#eef2f8" : "#0f172a", 1.7, true);

        const latest = slice[count - 1].energies;
        const e0 = hist[0].energies.mechanical;
        const relErr =
          Math.abs(e0) > 1e-6
            ? (Math.abs(latest.mechanical - e0) / Math.abs(e0)) * 100
            : 0;
        if (this.readoutEl) {
          this.readoutEl.textContent = `E ${latest.mechanical.toFixed(1)}J (Δ${relErr.toFixed(3)}%)`;
        }
      } else if (this.mode === "momentum") {
        let minV = -1;
        let maxV = 1;
        for (const f of slice) {
          const m = f.momentum;
          if (!m) continue;
          minV = Math.min(minV, m.px, m.py, m.lz * 0.25);
          maxV = Math.max(maxV, m.px, m.py, m.pMag, m.lz * 0.25);
        }
        const span = Math.max(1e-3, (maxV - minV) * 1.16);

        const plotMom = (getter, color, width = 1.5, dashed = false) => {
          ctx.save();
          ctx.strokeStyle = color;
          ctx.lineWidth = width;
          if (dashed) ctx.setLineDash([4, 3]);
          ctx.beginPath();
          for (let i = 0; i < count; i++) {
            const m = slice[i].momentum || { px: 0, py: 0, pMag: 0, lz: 0 };
            const val = getter(m);
            const x = (i / (count - 1)) * (w - 8) + 4;
            const y = h - 6 - ((val - minV) / span) * (h - 12);
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.stroke();
          ctx.restore();
        };

        plotMom((m) => m.px, "#38d9f5", 1.5);
        plotMom((m) => m.py, "#34d399", 1.5);
        plotMom((m) => m.lz * 0.25, "#f5ae52", 1.3);
        plotMom((m) => m.pMag, isDark ? "#eef2f8" : "#0f172a", 1.6, true);

        const latestM = slice[count - 1].momentum || world.computeMomentum();
        if (this.readoutEl) {
          this.readoutEl.textContent = `Px ${latestM.px.toFixed(2)} · Py ${latestM.py.toFixed(2)}`;
        }
      } else {
        let targetId = selectedBodyId;
        if (!targetId) {
          const dyn = world.bodies.find((b) => b.type === "dynamic");
          if (dyn) targetId = dyn.id;
        }
        if (!targetId) {
          const L = (zh, en) => (Physika.I18n ? Physika.I18n.L(zh, en) : zh);
          if (this.readoutEl) this.readoutEl.textContent = L("请选中动态刚体", "Select dynamic body");
          return;
        }

        const samples = slice
          .map((f) => f.bodies.find((b) => b.id === targetId))
          .filter(Boolean);
        if (samples.length < 2) return;

        let minV = -1;
        let maxV = 1;
        for (const s of samples) {
          const spd = Math.hypot(s.vx, s.vy);
          minV = Math.min(minV, s.vy, s.omega, s.y);
          maxV = Math.max(maxV, spd, s.vy, s.omega, s.y);
        }
        const span = Math.max(1e-3, (maxV - minV) * 1.15);

        const plotKin = (getter, color) => {
          ctx.strokeStyle = color;
          ctx.lineWidth = 1.5;
          ctx.beginPath();
          for (let i = 0; i < samples.length; i++) {
            const val = getter(samples[i]);
            const x = (i / (samples.length - 1)) * (w - 8) + 4;
            const y = h - 6 - ((val - minV) / span) * (h - 12);
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.stroke();
        };

        plotKin((s) => Math.hypot(s.vx, s.vy), "#38d9f5");
        plotKin((s) => s.vy, "#34d399");
        plotKin((s) => s.omega, "#f5ae52");
        plotKin((s) => s.y, "#fb7185");

        const last = samples[samples.length - 1];
        if (this.readoutEl) {
          this.readoutEl.textContent = `|v|=${Math.hypot(last.vx, last.vy).toFixed(2)} m/s`;
        }
      }
    }
  }

  Physika.TelemetryOscilloscope = TelemetryOscilloscope;
})();
