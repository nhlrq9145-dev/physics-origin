(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});
  const { Vec2 } = Physika;
  const TWO_PI = Math.PI * 2;
  const L = (zh, en) => (Physika.I18n ? Physika.I18n.L(zh, en) : zh);

  function hexToRgba(hex, alpha) {
    const clean = (hex || "#56b4f5").replace("#", "");
    const n = parseInt(clean, 16);
    const r = (n >> 16) & 255;
    const g = (n >> 8) & 255;
    const b = n & 255;
    return `rgba(${r},${g},${b},${alpha})`;
  }

  class ViewportRenderer {
    constructor(canvas) {
      this.canvas = canvas;
      this.ctx = canvas.getContext("2d");

      this.width = 800;
      this.height = 600;
      this.dpr = Math.min(window.devicePixelRatio || 1, 2);

      this.camX = 0;
      this.camY = 2.4;
      this.ppm = 72;

      this.theme = "obsidian";

      // Overlays
      this.showGrid = true;
      this.snapToGrid = true;
      this.showVelocity = true;
      this.showForces = true;
      this.showCoM = false; // Center-of-Mass marker + CoM reference frame tracking!
      this.showTrails = true;

      this.velScale = 0.22;
      this.forceScale = 0.045;

      this.hatchPatternDark = null;
      this.hatchPatternLight = null;
      this.buildHatchPatterns();
    }

    buildHatchPatterns() {
      const makePattern = (stroke) => {
        const c = document.createElement("canvas");
        c.width = 12;
        c.height = 12;
        const g = c.getContext("2d");
        g.strokeStyle = stroke;
        g.lineWidth = 1;
        g.beginPath();
        g.moveTo(0, 12);
        g.lineTo(12, 0);
        g.moveTo(-6, 6);
        g.lineTo(6, -6);
        g.moveTo(6, 18);
        g.lineTo(18, 6);
        g.stroke();
        return this.ctx.createPattern(c, "repeat");
      };
      this.hatchPatternDark = makePattern("rgba(180, 200, 230, 0.14)");
      this.hatchPatternLight = makePattern("rgba(30, 50, 80, 0.14)");
    }

    resize() {
      const rect = this.canvas.parentElement.getBoundingClientRect();
      this.width = Math.max(100, rect.width);
      this.height = Math.max(100, rect.height);
      this.dpr = Math.min(window.devicePixelRatio || 1, 2);

      this.canvas.width = Math.floor(this.width * this.dpr);
      this.canvas.height = Math.floor(this.height * this.dpr);
      this.ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    }

    resetCamera() {
      this.camX = 0;
      this.camY = 2.4;
      this.ppm = 72;
    }

    worldToScreen(wx, wy) {
      return {
        x: this.width * 0.5 + (wx - this.camX) * this.ppm,
        y: this.height * 0.5 - (wy - this.camY) * this.ppm,
      };
    }

    screenToWorld(sx, sy) {
      return {
        x: this.camX + (sx - this.width * 0.5) / this.ppm,
        y: this.camY - (sy - this.height * 0.5) / this.ppm,
      };
    }

    getGridStep() {
      const targetPx = 80;
      const raw = targetPx / this.ppm;
      const steps = [0.1, 0.2, 0.5, 1, 2, 5, 10, 20, 50];
      for (const s of steps) {
        if (s >= raw) return s;
      }
      return 50;
    }

    snapPoint(wx, wy, altPressed = false) {
      const active = altPressed ? !this.snapToGrid : this.snapToGrid;
      if (!active) return { x: wx, y: wy };
      const sub = this.getGridStep() * 0.2;
      return {
        x: Math.round(wx / sub) * sub,
        y: Math.round(wy / sub) * sub,
      };
    }

    render(world, editorState) {
      const ctx = this.ctx;
      const w = this.width;
      const h = this.height;
      const isDark = this.theme === "obsidian";

      // Follow Center of Mass smoothly when CoM Frame mode is enabled during simulation
      const com = world.computeCenterOfMass();
      if (this.showCoM && editorState.playing && com.mass > 0) {
        this.camX += (com.x - this.camX) * 0.12;
        this.camY += (com.y - this.camY) * 0.12;
      }

      // 1. Background
      const bgGrad = ctx.createRadialGradient(
        w * 0.5,
        h * 0.45,
        40,
        w * 0.5,
        h * 0.5,
        Math.hypot(w, h) * 0.65
      );
      if (isDark) {
        bgGrad.addColorStop(0, "#101622");
        bgGrad.addColorStop(1, "#080b11");
      } else {
        bgGrad.addColorStop(0, "#f7f9fc");
        bgGrad.addColorStop(1, "#e6edf6");
      }
      ctx.fillStyle = bgGrad;
      ctx.fillRect(0, 0, w, h);

      // 2. Fluid Buoyancy Layer (if active)
      if (world.buoyancyEnabled) {
        this.drawFluidLayer(ctx, world, isDark);
      }

      // 3. Metric Grid & Blender Axes
      if (this.showGrid) {
        this.drawMetricGrid(ctx, isDark);
      }

      // 4. Bounded Electromagnetic Field Zones (Magnetic ⊙/⊗, Electric E arrows, AC Cyclotron gaps)
      for (let i = 0; i < world.fields.length; i++) {
        const fz = world.fields[i];
        const isSel =
          editorState.selection?.kind === "field" &&
          editorState.selection.id === fz.id;
        this.drawFieldZone(ctx, fz, world.time, editorState.playing, isSel, isDark);
      }

      // 5. Special Global Field Badges (Magnetic Bz / Rotating Frame Omega / LJ Thermal)
      this.drawFieldIndicators(ctx, world, isDark);

      // 5b. Acoustic / Phase Wavefronts, Mach Cones & 2D Coherent Wave Interference
      this.drawWavefrontsAndInterference(ctx, world, isDark);

      // 5c. Lennard-Jones Intermolecular Crystal Bonds (when ljEnabled)
      if (world.ljEnabled) {
        this.drawLennardJonesBonds(ctx, world, isDark);
      }

      // 6. CoM Motion Trails
      if (this.showTrails) {
        this.drawTrails(ctx, world, isDark);
      }

      // 6. Background Constraints (Prismatic Rails, Pulleys, Gears, Springs, Rods)
      for (let i = 0; i < world.constraints.length; i++) {
        const c = world.constraints[i];
        if (c.kind !== "pin" && c.kind !== "weld") {
          const isSel =
            editorState.selection?.kind === "constraint" &&
            editorState.selection.id === c.id;
          this.drawConstraint(ctx, world, c, isSel, isDark);
        }
      }

      // 7. Rigid Bodies, Particles & Analytical Arc Tracks
      for (let i = 0; i < world.bodies.length; i++) {
        const b = world.bodies[i];
        const isSel =
          editorState.selection?.kind === "body" &&
          editorState.selection.id === b.id;
        const isHover = editorState.hoverBodyId === b.id;
        this.drawBody(ctx, b, isSel, isHover, isDark);
      }

      // 8. Foreground Joints (Pins, Torsional Springs, Welds)
      for (let i = 0; i < world.constraints.length; i++) {
        const c = world.constraints[i];
        if (c.kind === "pin" || c.kind === "weld") {
          const isSel =
            editorState.selection?.kind === "constraint" &&
            editorState.selection.id === c.id;
          this.drawConstraint(ctx, world, c, isSel, isDark);
        }
      }

      // 8b. Geometrical Optics Ray Tracing & Dispersion Spectra
      if (world.raySources && world.raySources.length > 0) {
        this.drawOpticalRaysAndSources(ctx, world, editorState, isDark);
      }

      // 9. System Center of Mass (CM) Marker & Barycenter Velocity
      if (this.showCoM && com.mass > 0) {
        this.drawSystemCoM(ctx, com, isDark);
      }

      // 10. Velocity Vectors (Lab or CoM Frame!)
      if (this.showVelocity) {
        this.drawVelocityVectors(ctx, world, editorState, com, isDark);
      }

      // 11. External Forces, Harmonic Drivers & Live Contact N / f
      if (this.showForces) {
        this.drawForceVectors(ctx, world, editorState, isDark);
      }

      // 12. Blender Transform Gizmo
      if (
        !editorState.playing &&
        editorState.activeTool === "select" &&
        editorState.selection?.kind === "body"
      ) {
        const selBody = world.getBodyById(editorState.selection.id);
        if (selBody) {
          this.drawTransformGizmo(ctx, selBody, isDark);
        }
      } else if (
        !editorState.playing &&
        editorState.activeTool === "select" &&
        editorState.selection?.kind === "field"
      ) {
        const selField = world.getFieldById(editorState.selection.id);
        if (selField) {
          this.drawTransformGizmo(
            ctx,
            { x: selField.x, y: selField.y, angle: selField.angle, boundRadius: Math.max(selField.width, selField.height) * 0.5, shape: "box" },
            isDark
          );
        }
      } else if (
        !editorState.playing &&
        editorState.activeTool === "select" &&
        editorState.selection?.kind === "ray"
      ) {
        const selRay = world.getRaySourceById(editorState.selection.id);
        if (selRay) {
          this.drawTransformGizmo(
            ctx,
            { x: selRay.x, y: selRay.y, angle: selRay.angle, boundRadius: 0.55, shape: "box" },
            isDark
          );
        }
      }

      // 13. Creation Ghost Preview
      if (editorState.ghost) {
        this.drawGhostPreview(ctx, world, editorState.ghost, isDark);
      }

      // 14. Scale Bar
      this.drawScaleBar(ctx, isDark);
    }

    drawFluidLayer(ctx, world, isDark) {
      const sy = this.worldToScreen(0, world.fluidLevelY).y;
      if (sy >= this.height) return;
      const top = Math.max(0, sy);
      ctx.save();
      const grad = ctx.createLinearGradient(0, top, 0, this.height);
      grad.addColorStop(0, isDark ? "rgba(38, 150, 212, 0.16)" : "rgba(14, 165, 233, 0.14)");
      grad.addColorStop(1, isDark ? "rgba(16, 68, 120, 0.30)" : "rgba(3, 105, 161, 0.22)");
      ctx.fillStyle = grad;
      ctx.fillRect(0, top, this.width, this.height - top);

      if (sy >= 0) {
        ctx.strokeStyle = isDark ? "rgba(56, 217, 245, 0.65)" : "rgba(2, 132, 199, 0.65)";
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.moveTo(0, sy);
        ctx.lineTo(this.width, sy);
        ctx.stroke();

        ctx.font = '10.5px "JetBrains Mono", monospace';
        ctx.fillStyle = ctx.strokeStyle;
        ctx.fillText(
          `${L("液面", "Fluid Surface")} y=${world.fluidLevelY.toFixed(2)}m (ρf=${world.fluidDensity})`,
          14,
          sy - 5
        );
      }
      ctx.restore();
    }

    drawFieldIndicators(ctx, world, isDark) {
      const tags = [];
      if (Math.abs(world.frameOmega) > 1e-4) {
        tags.push(`${L("旋转非惯性系", "Rotating Frame")} Ω = ${world.frameOmega.toFixed(2)} rad/s`);
      }
      if (Math.abs(world.magneticBz) > 1e-4) {
        const sym = world.magneticBz > 0 ? "⊙" : "⊗";
        tags.push(`${L("匀强磁场", "Uniform B")} ${sym} Bz = ${world.magneticBz.toFixed(2)} T`);
      }
      if (world.nBodyGravity) {
        tags.push(`${L("万有引力", "Gravitation")} G = ${world.G.toFixed(1)}`);
      }
      if (world.coulombEnabled) {
        tags.push(`${L("库仑静电场", "Coulomb")} kₑ = ${world.kCoulomb.toFixed(1)}`);
      }
      if (world.ljEnabled) {
        const th = world.computeThermalStats();
        tags.push(
          `${L("LJ分子动力学", "LJ Molecular Dynamics")} ε=${world.ljEpsilon.toFixed(1)} σ=${world.ljSigma.toFixed(2)}m · ⟨Ek⟩=${th.meanEk.toFixed(2)}J · v_rms=${th.rmsSpeed.toFixed(2)}m/s`
        );
      } else {
        const th = world.computeThermalStats();
        if (th.count >= 16) {
          tags.push(
            `${L("统计热力学", "Kinetic Theory")} N=${th.count} · ${L("平均平动动能 ", "")}⟨Ek⟩=${th.meanEk.toFixed(2)}J · v_rms=${th.rmsSpeed.toFixed(2)}m/s`
          );
        }
      }
      if (tags.length === 0) return;

      ctx.save();
      ctx.font = '500 11px "JetBrains Mono", "Noto Sans SC", monospace';
      ctx.fillStyle = isDark ? "rgba(245, 174, 82, 0.88)" : "rgba(180, 83, 9, 0.9)";
      ctx.fillText(tags.join("  ·  "), 16, 56);
      ctx.restore();
    }

    drawSystemCoM(ctx, com, isDark) {
      const p = this.worldToScreen(com.x, com.y);
      ctx.save();
      ctx.strokeStyle = "#f5ae52";
      ctx.fillStyle = "#f5ae52";
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.arc(p.x, p.y, 7, 0, TWO_PI);
      ctx.moveTo(p.x - 12, p.y);
      ctx.lineTo(p.x + 12, p.y);
      ctx.moveTo(p.x, p.y - 12);
      ctx.lineTo(p.x, p.y + 12);
      ctx.stroke();

      ctx.font = '600 10.5px "JetBrains Mono", monospace';
      ctx.fillText(
        `CM (${com.x.toFixed(2)}, ${com.y.toFixed(2)})`,
        p.x + 10,
        p.y - 9
      );
      ctx.restore();
    }

    drawMetricGrid(ctx, isDark) {
      const major = this.getGridStep();
      const minor = major / 5;
      const topLeft = this.screenToWorld(0, 0);
      const botRight = this.screenToWorld(this.width, this.height);

      ctx.strokeStyle = isDark
        ? "rgba(148, 170, 208, 0.042)"
        : "rgba(30, 58, 95, 0.055)";
      ctx.lineWidth = 1;
      ctx.beginPath();
      const xStartMin = Math.floor(topLeft.x / minor) * minor;
      for (let x = xStartMin; x <= botRight.x; x += minor) {
        const sx = Math.round(this.worldToScreen(x, 0).x) + 0.5;
        ctx.moveTo(sx, 0);
        ctx.lineTo(sx, this.height);
      }
      const yStartMin = Math.floor(botRight.y / minor) * minor;
      for (let y = yStartMin; y <= topLeft.y; y += minor) {
        const sy = Math.round(this.worldToScreen(0, y).y) + 0.5;
        ctx.moveTo(0, sy);
        ctx.lineTo(this.width, sy);
      }
      ctx.stroke();

      ctx.strokeStyle = isDark
        ? "rgba(148, 170, 208, 0.11)"
        : "rgba(30, 58, 95, 0.13)";
      ctx.beginPath();
      const xStartMaj = Math.floor(topLeft.x / major) * major;
      for (let x = xStartMaj; x <= botRight.x; x += major) {
        const sx = Math.round(this.worldToScreen(x, 0).x) + 0.5;
        ctx.moveTo(sx, 0);
        ctx.lineTo(sx, this.height);
      }
      const yStartMaj = Math.floor(botRight.y / major) * major;
      for (let y = yStartMaj; y <= topLeft.y; y += major) {
        const sy = Math.round(this.worldToScreen(0, y).y) + 0.5;
        ctx.moveTo(0, sy);
        ctx.lineTo(this.width, sy);
      }
      ctx.stroke();

      const origin = this.worldToScreen(0, 0);
      if (origin.y >= 0 && origin.y <= this.height) {
        ctx.strokeStyle = isDark ? "rgba(244, 92, 108, 0.55)" : "rgba(220, 38, 38, 0.5)";
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.moveTo(0, origin.y);
        ctx.lineTo(this.width, origin.y);
        ctx.stroke();
      }
      if (origin.x >= 0 && origin.x <= this.width) {
        ctx.strokeStyle = isDark ? "rgba(56, 214, 152, 0.55)" : "rgba(5, 150, 105, 0.5)";
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.moveTo(origin.x, 0);
        ctx.lineTo(origin.x, this.height);
        ctx.stroke();
      }

      ctx.font = '10px "JetBrains Mono", monospace';
      ctx.fillStyle = isDark ? "rgba(154, 167, 189, 0.52)" : "rgba(71, 85, 105, 0.65)";
      const labelY = Math.min(Math.max(origin.y + 13, 18), this.height - 8);
      for (let x = xStartMaj; x <= botRight.x; x += major) {
        if (Math.abs(x) < 1e-6) continue;
        const sx = this.worldToScreen(x, 0).x;
        const txt = Number.isInteger(major) ? `${Math.round(x)}m` : `${x.toFixed(1)}m`;
        ctx.fillText(txt, sx + 3, labelY);
      }
      const labelX = Math.min(Math.max(origin.x + 6, 8), this.width - 42);
      for (let y = yStartMaj; y <= topLeft.y; y += major) {
        if (Math.abs(y) < 1e-6) continue;
        const sy = this.worldToScreen(0, y).y;
        const txt = Number.isInteger(major) ? `${Math.round(y)}m` : `${y.toFixed(1)}m`;
        ctx.fillText(txt, labelX, sy - 4);
      }
    }

    drawTrails(ctx, world, isDark) {
      ctx.save();
      ctx.lineCap = "round";
      ctx.lineJoin = "round";
      for (const b of world.bodies) {
        if (b.type === "static" || b.trail.length < 2) continue;
        const n = b.trail.length;
        ctx.strokeStyle = hexToRgba(b.color, isDark ? 0.62 : 0.68);
        ctx.lineWidth = b.shape === "particle" ? 2.1 : 1.8;
        ctx.beginPath();
        for (let i = 0; i < n; i++) {
          const p = this.worldToScreen(b.trail[i].x, b.trail[i].y);
          if (i === 0) ctx.moveTo(p.x, p.y);
          else ctx.lineTo(p.x, p.y);
        }
        ctx.stroke();
      }
      ctx.restore();
    }

    drawBody(ctx, body, isSelected, isHover, isDark) {
      const center = this.worldToScreen(body.x, body.y);
      ctx.save();

      if (isSelected) {
        ctx.shadowColor = isDark ? "rgba(255, 166, 72, 0.55)" : "rgba(29, 111, 232, 0.4)";
        ctx.shadowBlur = 14;
      }

      if (body.shape === "particle") {
        const rPx = Math.max(4.5, body.radius * this.ppm);
        // Luminous jewel particle halo
        const halo = ctx.createRadialGradient(center.x, center.y, 1, center.x, center.y, rPx * 2.4);
        halo.addColorStop(0, hexToRgba(body.color, 0.55));
        halo.addColorStop(1, hexToRgba(body.color, 0));
        ctx.fillStyle = halo;
        ctx.beginPath();
        ctx.arc(center.x, center.y, rPx * 2.4, 0, TWO_PI);
        ctx.fill();

        ctx.fillStyle = body.color;
        ctx.strokeStyle = isSelected ? "#ffa94d" : "#ffffff";
        ctx.lineWidth = isSelected ? 2.2 : 1.4;
        ctx.beginPath();
        ctx.arc(center.x, center.y, rPx, 0, TWO_PI);
        ctx.fill();
        ctx.stroke();
      } else if (body.shape === "circle") {
        const rPx = Math.max(2, body.radius * this.ppm);
        ctx.beginPath();
        ctx.arc(center.x, center.y, rPx, 0, TWO_PI);
        if (body.hollow) {
          ctx.arc(center.x, center.y, rPx * 0.72, 0, TWO_PI, true);
        }

        if (body.opticalMode === "glass") {
          const grad = ctx.createRadialGradient(
            center.x - rPx * 0.3,
            center.y - rPx * 0.3,
            rPx * 0.05,
            center.x,
            center.y,
            rPx
          );
          grad.addColorStop(0, isDark ? "rgba(186, 230, 253, 0.34)" : "rgba(56, 189, 248, 0.28)");
          grad.addColorStop(1, isDark ? "rgba(56, 189, 248, 0.12)" : "rgba(14, 165, 233, 0.12)");
          ctx.fillStyle = grad;
          ctx.fill();
        } else if (body.type === "static") {
          ctx.fillStyle = isDark ? "#232d3d" : "#cbd5e1";
          ctx.fill();
          ctx.fillStyle = isDark ? this.hatchPatternDark : this.hatchPatternLight;
          ctx.fill();
        } else {
          const grad = ctx.createRadialGradient(
            center.x - rPx * 0.3,
            center.y - rPx * 0.3,
            rPx * 0.08,
            center.x,
            center.y,
            rPx
          );
          grad.addColorStop(0, hexToRgba(body.color, 0.95));
          grad.addColorStop(1, hexToRgba(body.color, 0.55));
          ctx.fillStyle = grad;
          ctx.fill();
        }

        ctx.shadowBlur = 0;
        ctx.lineWidth = isSelected ? 2.2 : isHover ? 1.8 : 1.3;
        ctx.strokeStyle = isSelected
          ? "#ffa94d"
          : isDark
          ? "rgba(235, 244, 255, 0.65)"
          : "rgba(15, 23, 42, 0.65)";
        ctx.stroke();

        ctx.strokeStyle = isDark
          ? "rgba(255, 255, 255, 0.34)"
          : "rgba(15, 23, 42, 0.32)";
        ctx.lineWidth = 1.1;
        for (let k = 0; k < 4; k++) {
          const ang = -body.angle + (k * Math.PI) / 2;
          const r0 = body.hollow ? rPx * 0.72 : 3;
          const r1 = k === 0 ? rPx : rPx * 0.85;
          ctx.beginPath();
          ctx.moveTo(center.x + Math.cos(ang) * r0, center.y + Math.sin(ang) * r0);
          ctx.lineTo(center.x + Math.cos(ang) * r1, center.y + Math.sin(ang) * r1);
          ctx.stroke();
        }
      } else if (body.shape === "arc") {
        // Precision Analytical Circular Arc Track / Semicircular Bowl / Loop-the-Loop
        const wc = body.getWorldArcCenter();
        const sc = this.worldToScreen(wc.x, wc.y);
        const rPx = body.radius * this.ppm;
        const thickPx = Math.max(4, body.wallThickness * this.ppm);

        // World angles CCW -> Screen canvas angles CW (negate angles!)
        const startWorld = body.angle + body.arcStart;
        const endWorld = startWorld + body.arcSweep;

        ctx.lineCap = "round";
        ctx.beginPath();
        ctx.arc(sc.x, sc.y, rPx, -startWorld, -endWorld, true);

        ctx.lineWidth = thickPx + (isSelected ? 3 : 2);
        ctx.strokeStyle = isSelected
          ? "#ffa94d"
          : isDark
          ? "rgba(226, 236, 250, 0.7)"
          : "rgba(15, 23, 42, 0.7)";
        ctx.stroke();

        ctx.shadowBlur = 0;
        ctx.lineWidth = Math.max(2, thickPx - 1.5);
        ctx.strokeStyle =
          body.opticalMode === "mirror"
            ? isDark
              ? "#bae6fd"
              : "#0284c7"
            : body.type === "static"
            ? isDark
              ? "#253246"
              : "#cbd5e1"
            : hexToRgba(body.color, 0.82);
        ctx.stroke();

        // Subtle center-of-curvature crosshair tick
        ctx.strokeStyle = isDark ? "rgba(148,168,200,0.28)" : "rgba(51,65,85,0.28)";
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.moveTo(sc.x - 5, sc.y);
        ctx.lineTo(sc.x + 5, sc.y);
        ctx.moveTo(sc.x, sc.y - 5);
        ctx.lineTo(sc.x, sc.y + 5);
        ctx.stroke();
      } else if (body.shape === "conveyor") {
        // Dedicated Conveyor Belt Renderer: Stadium Belt + Spinning End Rollers + Marching Chevrons!
        const verts = body.worldVerts;
        if (verts.length >= 4) {
          ctx.beginPath();
          for (let i = 0; i < verts.length; i++) {
            const sp = this.worldToScreen(verts[i].x, verts[i].y);
            if (i === 0) ctx.moveTo(sp.x, sp.y);
            else ctx.lineTo(sp.x, sp.y);
          }
          ctx.closePath();
          ctx.fillStyle = isDark ? "#1d2636" : "#cbd5e1";
          ctx.fill();
          ctx.shadowBlur = 0;
          ctx.lineWidth = isSelected ? 2.4 : 1.8;
          ctx.strokeStyle = isSelected ? "#ffa94d" : "#f5ae52";
          ctx.stroke();

          // End rollers & animated surface chevrons in local coordinates
          const rEnd = body.height * 0.5;
          const flatHalf = Math.max(0.1, body.width * 0.5 - rEnd);
          const rollerPhase = -(body.beltPhase || 0) / Math.max(0.05, rEnd);

          for (const side of [-1, 1]) {
            const rw = body.localToWorld({ x: side * flatHalf, y: 0 });
            const rs = this.worldToScreen(rw.x, rw.y);
            const rPx = Math.max(4, (rEnd - 0.04) * this.ppm);
            ctx.fillStyle = isDark ? "#0f1726" : "#94a3b8";
            ctx.strokeStyle = isDark ? "rgba(245,174,82,0.7)" : "#475569";
            ctx.lineWidth = 1.3;
            ctx.beginPath();
            ctx.arc(rs.x, rs.y, rPx, 0, TWO_PI);
            ctx.fill();
            ctx.stroke();

            for (let k = 0; k < 3; k++) {
              const aSpoke = -body.angle - rollerPhase + (k * TWO_PI) / 3;
              ctx.beginPath();
              ctx.moveTo(rs.x, rs.y);
              ctx.lineTo(rs.x + Math.cos(aSpoke) * rPx, rs.y + Math.sin(aSpoke) * rPx);
              ctx.stroke();
            }
          }

          // Animated directional belt chevrons along top surface
          const spacing = 0.65;
          const span = flatHalf * 2;
          const count = Math.max(2, Math.floor(span / spacing));
          const offset = (((body.beltPhase || 0) % spacing) + spacing) % spacing;
          const dir = body.beltSpeed >= 0 ? 1 : -1;

          ctx.strokeStyle = isDark ? "rgba(245, 174, 82, 0.85)" : "rgba(180, 83, 9, 0.85)";
          ctx.lineWidth = 1.5;
          for (let i = 0; i <= count; i++) {
            const lx = -flatHalf + ((i * spacing + offset) % span);
            if (lx < -flatHalf + 0.08 || lx > flatHalf - 0.08) continue;
            const pTip = this.worldToScreen(
              ...Object.values(body.localToWorld({ x: lx + 0.07 * dir, y: rEnd }))
            );
            const pTop = this.worldToScreen(
              ...Object.values(body.localToWorld({ x: lx - 0.06 * dir, y: rEnd + 0.06 }))
            );
            const pBot = this.worldToScreen(
              ...Object.values(body.localToWorld({ x: lx - 0.06 * dir, y: rEnd - 0.06 }))
            );
            ctx.beginPath();
            ctx.moveTo(pTop.x, pTop.y);
            ctx.lineTo(pTip.x, pTip.y);
            ctx.lineTo(pBot.x, pBot.y);
            ctx.stroke();
          }

          // Belt speed badge
          ctx.font = '500 10.5px "JetBrains Mono", monospace';
          ctx.fillStyle = isDark ? "#f5ae52" : "#b45309";
          const signStr = body.beltSpeed >= 0 ? "+" : "";
          const accelStr =
            Math.abs(body.beltAccel) > 1e-3 ? ` a=${body.beltAccel.toFixed(1)}` : "";
          ctx.fillText(
            `${L("传送带", "Belt")} v=${signStr}${body.beltSpeed.toFixed(2)}m/s${accelStr}`,
            center.x - 54,
            center.y + 4
          );
        }
      } else if (
        body.opticalMode === "glass" &&
        body.lensType &&
        body.lensType !== "none" &&
        Physika.OpticsEngine
      ) {
        // Precision Smooth Spherical Lens Renderer (Biconvex / Biconcave / Planoconvex)
        this.drawSphericalLensBody(ctx, body, isSelected, isHover, isDark);
      } else {
        const verts = body.worldVerts;
        if (verts.length < 3) {
          ctx.restore();
          return;
        }

        ctx.beginPath();
        for (let i = 0; i < verts.length; i++) {
          const sp = this.worldToScreen(verts[i].x, verts[i].y);
          if (i === 0) ctx.moveTo(sp.x, sp.y);
          else ctx.lineTo(sp.x, sp.y);
        }
        ctx.closePath();

        if (body.opticalMode === "glass") {
          const topP = this.worldToScreen(body.x, body.aabb.maxY);
          const botP = this.worldToScreen(body.x, body.aabb.minY);
          const grad = ctx.createLinearGradient(topP.x, topP.y, botP.x, botP.y);
          grad.addColorStop(0, isDark ? "rgba(186, 230, 253, 0.30)" : "rgba(56, 189, 248, 0.25)");
          grad.addColorStop(1, isDark ? "rgba(56, 189, 248, 0.11)" : "rgba(2, 132, 199, 0.11)");
          ctx.fillStyle = grad;
          ctx.fill();
        } else if (body.opticalMode === "mirror") {
          ctx.fillStyle = isDark ? "rgba(186, 230, 253, 0.24)" : "rgba(148, 163, 184, 0.45)";
          ctx.fill();
        } else if (body.type === "static") {
          ctx.fillStyle = isDark ? "#1e2736" : "#cbd5e1";
          ctx.fill();
          ctx.fillStyle = isDark ? this.hatchPatternDark : this.hatchPatternLight;
          ctx.fill();
        } else {
          const topP = this.worldToScreen(body.x, body.aabb.maxY);
          const botP = this.worldToScreen(body.x, body.aabb.minY);
          const grad = ctx.createLinearGradient(topP.x, topP.y, botP.x, botP.y);
          grad.addColorStop(0, hexToRgba(body.color, 0.88));
          grad.addColorStop(1, hexToRgba(body.color, 0.56));
          ctx.fillStyle = grad;
          ctx.fill();
        }

        ctx.shadowBlur = 0;
        ctx.lineWidth = isSelected ? 2.2 : isHover ? 1.8 : 1.4;
        ctx.strokeStyle = isSelected
          ? "#ffa94d"
          : body.opticalMode === "glass" || body.opticalMode === "mirror"
          ? isDark
            ? "rgba(125, 211, 252, 0.85)"
            : "rgba(2, 132, 199, 0.85)"
          : isDark
          ? "rgba(226, 236, 250, 0.62)"
          : "rgba(15, 23, 42, 0.65)";
        ctx.stroke();
      }

      if (body.opticalMode === "glass") {
        ctx.font = '500 9.5px "JetBrains Mono", monospace';
        ctx.fillStyle = isDark ? "rgba(186, 230, 253, 0.85)" : "rgba(3, 105, 161, 0.9)";
        ctx.fillText(`n=${body.refractiveIndex.toFixed(2)}`, center.x - 16, center.y + 4);
      }

      // Charge (+/- q) or Conductor (I A) badge
      if (Math.abs(body.charge) > 1e-4) {
        ctx.font = '600 10px "JetBrains Mono", monospace';
        ctx.fillStyle = body.charge > 0 ? "#fb7185" : "#38d9f5";
        const sign = body.charge > 0 ? "+" : "";
        ctx.fillText(`${sign}${body.charge.toFixed(1)}C`, center.x + 7, center.y - 8);
      }
      if (body.isConductor) {
        ctx.strokeStyle = "#f5ae52";
        ctx.lineWidth = 2.0;
        ctx.beginPath();
        ctx.arc(center.x, center.y, 6, 0, TWO_PI);
        ctx.stroke();
        if (body.capacitorC > 0) {
          ctx.font = '600 10px "JetBrains Mono", monospace';
          ctx.fillStyle = "#38d9f5";
          ctx.fillText(
            `Uc=${body.capU.toFixed(1)}V · I=${body.inducedCurrent.toFixed(1)}A`,
            center.x + 9,
            center.y - 8
          );
        } else if (Math.abs(body.inducedCurrent) > 0.01) {
          ctx.font = '600 10px "JetBrains Mono", monospace';
          ctx.fillStyle = "#f5ae52";
          ctx.fillText(`I=${body.inducedCurrent.toFixed(2)}A`, center.x + 9, center.y - 8);
        }
      }

      // CoM Reticle for Dynamic Rigid Bodies
      if (body.type === "dynamic" && body.shape !== "particle") {
        ctx.fillStyle = isDark ? "rgba(255,255,255,0.85)" : "rgba(15,23,42,0.85)";
        ctx.beginPath();
        ctx.arc(center.x, center.y, 3.2, 0, TWO_PI);
        ctx.fill();
        ctx.fillStyle = "#090c12";
        ctx.beginPath();
        ctx.moveTo(center.x, center.y);
        ctx.arc(center.x, center.y, 3.2, 0, Math.PI * 0.5);
        ctx.closePath();
        ctx.fill();
        ctx.beginPath();
        ctx.moveTo(center.x, center.y);
        ctx.arc(center.x, center.y, 3.2, Math.PI, Math.PI * 1.5);
        ctx.closePath();
        ctx.fill();
      }

      ctx.restore();
    }

    drawConstraint(ctx, world, c, isSelected, isDark) {
      ctx.save();
      const highlight = "#ffa94d";

      if (c.kind === "spring") {
        const { pA, pB } = c.getWorldAnchors(world);
        const sA = this.worldToScreen(pA.x, pA.y);
        const sB = this.worldToScreen(pB.x, pB.y);
        const dx = sB.x - sA.x;
        const dy = sB.y - sA.y;
        const len = Math.hypot(dx, dy);
        if (len > 2) {
          const ux = dx / len;
          const uy = dy / len;
          const nx = -uy;
          const ny = ux;

          const strain = (c.currentLength - c.restLength) / Math.max(0.1, c.restLength);
          let stroke = isSelected ? highlight : isDark ? "#cbd5e1" : "#334155";
          if (!isSelected) {
            if (strain > 0.04) stroke = "#f5ae52";
            else if (strain < -0.04) stroke = "#38d9f5";
          }

          ctx.strokeStyle = stroke;
          ctx.lineWidth = isSelected ? 2.3 : 1.7;
          ctx.lineJoin = "round";
          ctx.beginPath();
          ctx.moveTo(sA.x, sA.y);

          const lead = Math.min(12, len * 0.14);
          ctx.lineTo(sA.x + ux * lead, sA.y + uy * lead);

          const coils = 12;
          const amp = 6.5;
          const coilSpan = len - 2 * lead;
          for (let i = 1; i < coils; i++) {
            const t = i / coils;
            const side = i % 2 === 0 ? 1 : -1;
            ctx.lineTo(
              sA.x + ux * (lead + coilSpan * t) + nx * amp * side,
              sA.y + uy * (lead + coilSpan * t) + ny * amp * side
            );
          }

          ctx.lineTo(sB.x - ux * lead, sB.y - uy * lead);
          ctx.lineTo(sB.x, sB.y);
          ctx.stroke();

          this.drawJointPinDot(ctx, sA.x, sA.y, stroke);
          this.drawJointPinDot(ctx, sB.x, sB.y, stroke);
        }
      } else if (c.kind === "rod") {
        const { pA, pB } = c.getWorldAnchors(world);
        const sA = this.worldToScreen(pA.x, pA.y);
        const sB = this.worldToScreen(pB.x, pB.y);

        ctx.strokeStyle = isSelected ? highlight : isDark ? "#e2e8f0" : "#1e293b";
        ctx.lineWidth = isSelected ? 3.2 : c.ropeOnly ? 1.8 : 2.6;
        if (c.ropeOnly) ctx.setLineDash([5, 4]);
        ctx.beginPath();
        ctx.moveTo(sA.x, sA.y);
        ctx.lineTo(sB.x, sB.y);
        ctx.stroke();
        ctx.setLineDash([]);

        this.drawJointPinDot(ctx, sA.x, sA.y, ctx.strokeStyle);
        this.drawJointPinDot(ctx, sB.x, sB.y, ctx.strokeStyle);
      } else if (c.kind === "prismatic") {
        const { pA, pB, axisW } = c.getWorldAnchors(world);
        const halfSpan = (c.guideLength || 6.0) * 0.5;
        const r1 = this.worldToScreen(pA.x - axisW.x * halfSpan, pA.y - axisW.y * halfSpan);
        const r2 = this.worldToScreen(pA.x + axisW.x * halfSpan, pA.y + axisW.y * halfSpan);
        const sB = this.worldToScreen(pB.x, pB.y);

        const col = isSelected ? highlight : isDark ? "rgba(120, 196, 255, 0.55)" : "rgba(29, 111, 232, 0.55)";
        const dx = r2.x - r1.x;
        const dy = r2.y - r1.y;
        const len = Math.hypot(dx, dy) || 1;
        const nx = (-dy / len) * 5;
        const ny = (dx / len) * 5;

        // Parallel dual linear guide rails
        ctx.strokeStyle = col;
        ctx.lineWidth = isSelected ? 2.0 : 1.3;
        ctx.beginPath();
        ctx.moveTo(r1.x + nx, r1.y + ny);
        ctx.lineTo(r2.x + nx, r2.y + ny);
        ctx.moveTo(r1.x - nx, r1.y - ny);
        ctx.lineTo(r2.x - nx, r2.y - ny);
        ctx.stroke();

        // Slider sleeve block at pB
        ctx.save();
        ctx.translate(sB.x, sB.y);
        ctx.rotate(Math.atan2(dy, dx));
        ctx.fillStyle = isDark ? "#172336" : "#e2e8f0";
        ctx.strokeStyle = isSelected ? highlight : "#38d9f5";
        ctx.lineWidth = 1.6;
        ctx.fillRect(-10, -7, 20, 14);
        ctx.strokeRect(-10, -7, 20, 14);
        ctx.restore();
      } else if (c.kind === "weld") {
        if (c.broken) {
          ctx.restore();
          return;
        }
        const { pA, pB } = c.getWorldAnchors(world);
        const pt = this.worldToScreen((pA.x + pB.x) * 0.5, (pA.y + pB.y) * 0.5);
        const col = isSelected ? highlight : "#a78bfa";
        ctx.strokeStyle = col;
        ctx.fillStyle = isDark ? "#18142c" : "#f3e8ff";
        ctx.lineWidth = 1.8;
        ctx.beginPath();
        ctx.rect(pt.x - 6, pt.y - 6, 12, 12);
        ctx.fill();
        ctx.stroke();
        ctx.beginPath();
        ctx.moveTo(pt.x - 4, pt.y - 4);
        ctx.lineTo(pt.x + 4, pt.y + 4);
        ctx.moveTo(pt.x + 4, pt.y - 4);
        ctx.lineTo(pt.x - 4, pt.y + 4);
        ctx.stroke();
      } else if (c.kind === "gear") {
        const a = world.getBodyById(c.bodyAId);
        const b = world.getBodyById(c.bodyBId);
        if (a && b) {
          const sA = this.worldToScreen(a.x, a.y);
          const sB = this.worldToScreen(b.x, b.y);
          const col = isSelected ? highlight : "#e6b85c";
          ctx.strokeStyle = col;
          ctx.lineWidth = 1.4;
          ctx.setLineDash([4, 3]);
          // Pitch circles + coupling line
          ctx.beginPath();
          ctx.arc(sA.x, sA.y, (a.radius || 0.5) * this.ppm * 0.92, 0, TWO_PI);
          ctx.stroke();
          ctx.beginPath();
          ctx.arc(sB.x, sB.y, (b.radius || 0.5) * this.ppm * 0.92, 0, TWO_PI);
          ctx.stroke();
          ctx.beginPath();
          ctx.moveTo(sA.x, sA.y);
          ctx.lineTo(sB.x, sB.y);
          ctx.stroke();
          ctx.setLineDash([]);
        }
      } else if (c.kind === "pulley") {
        const { pA, pB, sA, sB } = c.getWorldAnchors(world);
        const scrPA = this.worldToScreen(pA.x, pA.y);
        const scrPB = this.worldToScreen(pB.x, pB.y);
        const scrSA = this.worldToScreen(sA.x, sA.y);
        const scrSB = this.worldToScreen(sB.x, sB.y);

        const wheelR = 11;
        const ropeColor = isSelected ? highlight : "#e2b15b";

        ctx.strokeStyle = isDark ? "rgba(148,168,200,0.4)" : "rgba(51,65,85,0.4)";
        ctx.lineWidth = 3;
        ctx.beginPath();
        ctx.moveTo(scrSA.x, scrSA.y);
        ctx.lineTo(scrSB.x, scrSB.y);
        ctx.stroke();

        for (const sw of [scrSA, scrSB]) {
          ctx.fillStyle = isDark ? "#1e293b" : "#e2e8f0";
          ctx.strokeStyle = ropeColor;
          ctx.lineWidth = 1.8;
          ctx.beginPath();
          ctx.arc(sw.x, sw.y, wheelR, 0, TWO_PI);
          ctx.fill();
          ctx.stroke();
          this.drawJointPinDot(ctx, sw.x, sw.y, ropeColor);
        }

        ctx.strokeStyle = ropeColor;
        ctx.lineWidth = isSelected ? 2.4 : 1.7;
        ctx.beginPath();
        ctx.moveTo(scrPA.x, scrPA.y);
        ctx.lineTo(scrSA.x, scrSA.y);
        ctx.lineTo(scrSB.x, scrSB.y);
        ctx.lineTo(scrPB.x, scrPB.y);
        ctx.stroke();

        this.drawJointPinDot(ctx, scrPA.x, scrPA.y, ropeColor);
        this.drawJointPinDot(ctx, scrPB.x, scrPB.y, ropeColor);
      } else if (c.kind === "pin") {
        const { pA, pB } = c.getWorldAnchors(world);
        const pt = this.worldToScreen((pA.x + pB.x) * 0.5, (pA.y + pB.y) * 0.5);
        const col = isSelected ? highlight : "#38d9f5";

        if (!c.bodyAId || !c.bodyBId) {
          ctx.strokeStyle = col;
          ctx.fillStyle = isDark ? "rgba(56,217,245,0.14)" : "rgba(8,145,178,0.14)";
          ctx.lineWidth = 1.5;
          ctx.beginPath();
          ctx.moveTo(pt.x, pt.y);
          ctx.lineTo(pt.x - 9, pt.y + 13);
          ctx.lineTo(pt.x + 9, pt.y + 13);
          ctx.closePath();
          ctx.fill();
          ctx.stroke();
        }

        // Torsional spring hairspring spiral
        if (c.torsionStiffness > 0) {
          ctx.strokeStyle = "#a78bfa";
          ctx.lineWidth = 1.4;
          ctx.beginPath();
          for (let s = 0; s <= 36; s++) {
            const ang = (s / 36) * Math.PI * 3.5;
            const r = 4 + (s / 36) * 11;
            const sx = pt.x + Math.cos(ang) * r;
            const sy = pt.y + Math.sin(ang) * r;
            if (s === 0) ctx.moveTo(sx, sy);
            else ctx.lineTo(sx, sy);
          }
          ctx.stroke();
        }

        ctx.fillStyle = isDark ? "#0d131f" : "#ffffff";
        ctx.strokeStyle = col;
        ctx.lineWidth = isSelected ? 2.2 : 1.7;
        ctx.beginPath();
        ctx.arc(pt.x, pt.y, 5.5, 0, TWO_PI);
        ctx.fill();
        ctx.stroke();

        ctx.fillStyle = col;
        ctx.beginPath();
        ctx.arc(pt.x, pt.y, 2, 0, TWO_PI);
        ctx.fill();

        if (c.motorEnabled) {
          ctx.strokeStyle = "#f5ae52";
          ctx.lineWidth = 1.5;
          ctx.beginPath();
          ctx.arc(pt.x, pt.y, 11, -0.6, Math.PI * 1.1);
          ctx.stroke();
        }
      }

      ctx.restore();
    }

    drawJointPinDot(ctx, x, y, color) {
      ctx.save();
      ctx.fillStyle = color;
      ctx.beginPath();
      ctx.arc(x, y, 3.2, 0, TWO_PI);
      ctx.fill();
      ctx.restore();
    }

    drawArrow(ctx, x1, y1, x2, y2, color, lineWidth = 2, headLen = 8, handleTip = false) {
      const dx = x2 - x1;
      const dy = y2 - y1;
      const len = Math.hypot(dx, dy);
      if (len < 2) return;
      const ang = Math.atan2(dy, dx);

      ctx.save();
      ctx.strokeStyle = color;
      ctx.fillStyle = color;
      ctx.lineWidth = lineWidth;
      ctx.lineCap = "round";

      ctx.beginPath();
      ctx.moveTo(x1, y1);
      ctx.lineTo(x2, y2);
      ctx.stroke();

      ctx.beginPath();
      ctx.moveTo(x2, y2);
      ctx.lineTo(x2 - headLen * Math.cos(ang - 0.42), y2 - headLen * Math.sin(ang - 0.42));
      ctx.lineTo(x2 - headLen * Math.cos(ang + 0.42), y2 - headLen * Math.sin(ang + 0.42));
      ctx.closePath();
      ctx.fill();

      if (handleTip) {
        ctx.strokeStyle = "#ffffff";
        ctx.lineWidth = 1.1;
        ctx.beginPath();
        ctx.arc(x2, y2, 4.2, 0, TWO_PI);
        ctx.stroke();
      }
      ctx.restore();
    }

    drawVelocityVectors(ctx, world, editorState, com, isDark) {
      const col = isDark ? "#38d9f5" : "#0891b2";
      const relCoM = this.showCoM && editorState.playing && com.mass > 0;

      for (const b of world.bodies) {
        if (b.type === "static") continue;
        const vx = relCoM ? b.vx - com.vx : b.vx;
        const vy = relCoM ? b.vy - com.vy : b.vy;
        const speed = Math.hypot(vx, vy);
        if (speed < 0.02) continue;

        const p0 = this.worldToScreen(b.x, b.y);
        const p1 = this.worldToScreen(
          b.x + vx * this.velScale,
          b.y + vy * this.velScale
        );

        if (!editorState.playing && b.type === "dynamic") {
          ctx.save();
          ctx.strokeStyle = isDark
            ? "rgba(56, 217, 245, 0.34)"
            : "rgba(8, 145, 178, 0.38)";
          ctx.lineWidth = 1.2;
          ctx.setLineDash([4, 4]);
          ctx.beginPath();
          for (let step = 0; step <= 40; step++) {
            const tau = step * 0.05;
            const wx = b.x + b.vx * tau + 0.5 * world.gravity.x * tau * tau;
            const wy = b.y + b.vy * tau + 0.5 * world.gravity.y * tau * tau;
            const sp = this.worldToScreen(wx, wy);
            if (step === 0) ctx.moveTo(sp.x, sp.y);
            else ctx.lineTo(sp.x, sp.y);
          }
          ctx.stroke();
          ctx.setLineDash([]);
          ctx.restore();
        }

        this.drawArrow(ctx, p0.x, p0.y, p1.x, p1.y, col, 2.0, 8.5, !editorState.playing);

        ctx.save();
        ctx.font = '500 10.5px "JetBrains Mono", monospace';
        ctx.lineWidth = 3;
        ctx.strokeStyle = isDark ? "rgba(8, 11, 17, 0.85)" : "rgba(255, 255, 255, 0.88)";
        const lbl = `${relCoM ? "v'" : "v"}=${speed.toFixed(2)}m/s`;
        ctx.strokeText(lbl, p1.x + 6, p1.y + 13);
        ctx.fillStyle = col;
        ctx.fillText(lbl, p1.x + 6, p1.y + 13);
        ctx.restore();
      }
    }

    drawForceVectors(ctx, world, editorState, isDark) {
      const fCol = isDark ? "#f5ae52" : "#d97706";

      for (const b of world.bodies) {
        for (const f of b.forces) {
          if (!f.enabled) continue;
          if (editorState.playing && f.duration > 0 && world.time > f.duration) continue;

          const wp = b.localToWorld(f.localAnchor);
          const wf = b.getWorldForceVector(f, editorState.playing ? world.time : 0);
          const mag = Math.hypot(wf.x, wf.y);
          if (mag < 0.05 && f.waveform !== "sine") continue;

          const p0 = this.worldToScreen(wp.x, wp.y);
          const p1 = this.worldToScreen(
            wp.x + wf.x * this.forceScale,
            wp.y + wf.y * this.forceScale
          );

          ctx.save();
          ctx.fillStyle = fCol;
          ctx.beginPath();
          ctx.arc(p0.x, p0.y, 3.3, 0, TWO_PI);
          ctx.fill();
          ctx.restore();

          if (mag >= 0.05) {
            this.drawArrow(ctx, p0.x, p0.y, p1.x, p1.y, fCol, 2.2, 9, !editorState.playing);
          }

          ctx.save();
          ctx.font = '500 10.5px "JetBrains Mono", monospace';
          const tag = f.waveform === "sine" ? `F~(${f.freq}Hz)` : f.space === "local" ? L("F(随体)", "F(local)") : "F";
          const txt = `${tag}=${mag.toFixed(1)}N`;
          ctx.lineWidth = 3;
          ctx.strokeStyle = isDark ? "rgba(8, 11, 17, 0.85)" : "rgba(255, 255, 255, 0.88)";
          ctx.strokeText(txt, p1.x + 6, p1.y - 7);
          ctx.fillStyle = fCol;
          ctx.fillText(txt, p1.x + 6, p1.y - 7);
          ctx.restore();
        }
      }

      const nCol = isDark ? "#34d399" : "#059669";
      const fricCol = isDark ? "#fb7185" : "#e11d48";

      for (const c of world.liveContacts) {
        const p0 = this.worldToScreen(c.x, c.y);
        const nLen = Math.min(2.6, c.normalForce * 0.025);
        if (nLen > 0.05) {
          const pn = this.worldToScreen(c.x + c.nx * nLen, c.y + c.ny * nLen);
          this.drawArrow(ctx, p0.x, p0.y, pn.x, pn.y, nCol, 1.6, 6.5, false);
        }
        const fLen = Math.min(2.2, Math.abs(c.frictionForce) * 0.035);
        if (fLen > 0.05) {
          const sign = Math.sign(c.frictionForce);
          const pf = this.worldToScreen(
            c.x + c.tx * sign * fLen,
            c.y + c.ty * sign * fLen
          );
          this.drawArrow(ctx, p0.x, p0.y, pf.x, pf.y, fricCol, 1.5, 6, false);
        }
      }
    }

    drawTransformGizmo(ctx, body, isDark) {
      const c = this.worldToScreen(body.x, body.y);
      const axisLen = 58;
      const rotRadius = Math.max(44, body.boundRadius * this.ppm + 18);

      ctx.save();

      if (body.shape !== "particle") {
        ctx.strokeStyle = isDark
          ? "rgba(255, 180, 92, 0.45)"
          : "rgba(29, 111, 232, 0.45)";
        ctx.lineWidth = 1.2;
        ctx.setLineDash([4, 4]);
        ctx.beginPath();
        ctx.arc(c.x, c.y, rotRadius, 0, TWO_PI);
        ctx.stroke();
        ctx.setLineDash([]);

        const knobX = c.x + Math.cos(-body.angle) * rotRadius;
        const knobY = c.y + Math.sin(-body.angle) * rotRadius;
        ctx.fillStyle = "#ffa94d";
        ctx.strokeStyle = "#ffffff";
        ctx.lineWidth = 1.3;
        ctx.beginPath();
        ctx.arc(knobX, knobY, 5.5, 0, TWO_PI);
        ctx.fill();
        ctx.stroke();
      }

      this.drawArrow(ctx, c.x, c.y, c.x + axisLen, c.y, "#ff5e6c", 2.2, 8.5, false);
      this.drawArrow(ctx, c.x, c.y, c.x, c.y - axisLen, "#38e29d", 2.2, 8.5, false);

      ctx.fillStyle = "rgba(255, 255, 255, 0.9)";
      ctx.strokeStyle = "#111827";
      ctx.lineWidth = 1.2;
      ctx.fillRect(c.x - 4.5, c.y - 4.5, 9, 9);
      ctx.strokeRect(c.x - 4.5, c.y - 4.5, 9, 9);

      ctx.restore();
    }

    drawGhostPreview(ctx, world, ghost, isDark) {
      ctx.save();
      ctx.strokeStyle = "#4ea8ff";
      ctx.fillStyle = "rgba(78, 168, 255, 0.16)";
      ctx.lineWidth = 1.6;
      ctx.setLineDash([5, 4]);

      if (ghost.type === "box" || ghost.type === "wedge") {
        const p1 = this.worldToScreen(ghost.x0, ghost.y0);
        const p2 = this.worldToScreen(ghost.x1, ghost.y1);
        const left = Math.min(p1.x, p2.x);
        const top = Math.min(p1.y, p2.y);
        const w = Math.abs(p2.x - p1.x);
        const h = Math.abs(p2.y - p1.y);
        if (ghost.type === "box") {
          ctx.fillRect(left, top, w, h);
          ctx.strokeRect(left, top, w, h);
        } else {
          ctx.beginPath();
          ctx.moveTo(left, top + h);
          ctx.lineTo(left + w, top + h);
          ctx.lineTo(p2.x >= p1.x ? left : left + w, top);
          ctx.closePath();
          ctx.fill();
          ctx.stroke();
        }
        ctx.setLineDash([]);
        ctx.fillStyle = isDark ? "#eef2f8" : "#0f172a";
        ctx.font = '11px "JetBrains Mono", monospace';
        ctx.fillText(
          `${Math.abs(ghost.x1 - ghost.x0).toFixed(2)}m × ${Math.abs(ghost.y1 - ghost.y0).toFixed(2)}m`,
          left + 4,
          top - 6
        );
      } else if (ghost.type === "circle" || ghost.type === "arc") {
        const c = this.worldToScreen(ghost.x0, ghost.y0);
        const rWorld = Math.max(0.3, Math.hypot(ghost.x1 - ghost.x0, ghost.y1 - ghost.y0));
        const r = rWorld * this.ppm;
        ctx.beginPath();
        if (ghost.type === "arc") {
          ctx.arc(c.x, c.y, r, 0, Math.PI, false); // Bottom semicircle preview
          ctx.lineWidth = 8;
          ctx.stroke();
        } else {
          ctx.arc(c.x, c.y, r, 0, TWO_PI);
          ctx.fill();
          ctx.stroke();
        }
        ctx.setLineDash([]);
        ctx.fillStyle = isDark ? "#eef2f8" : "#0f172a";
        ctx.font = '11px "JetBrains Mono", monospace';
        ctx.fillText(`R = ${rWorld.toFixed(2)}m`, c.x + 6, c.y - 6);
      } else if (ghost.type === "field") {
        const p1 = this.worldToScreen(ghost.x0, ghost.y0);
        const p2 = this.worldToScreen(ghost.x1, ghost.y1);
        const left = Math.min(p1.x, p2.x);
        const top = Math.min(p1.y, p2.y);
        const w = Math.abs(p2.x - p1.x);
        const h = Math.abs(p2.y - p1.y);
        ctx.strokeStyle = "#38d9f5";
        ctx.fillStyle = "rgba(56, 217, 245, 0.10)";
        ctx.fillRect(left, top, w, h);
        ctx.strokeRect(left, top, w, h);
        ctx.setLineDash([]);
        ctx.fillStyle = "#38d9f5";
        ctx.font = '11px "JetBrains Mono", monospace';
        ctx.fillText(
          `${L("有界电磁场", "EM Zone")} ${Math.abs(ghost.x1 - ghost.x0).toFixed(2)}m × ${Math.abs(ghost.y1 - ghost.y0).toFixed(2)}m`,
          left + 4,
          top - 6
        );
      } else if (ghost.type === "line") {
        const p1 = this.worldToScreen(ghost.x0, ghost.y0);
        const p2 = this.worldToScreen(ghost.x1, ghost.y1);
        ctx.strokeStyle = ghost.color || "#38d9f5";
        ctx.beginPath();
        ctx.moveTo(p1.x, p1.y);
        ctx.lineTo(p2.x, p2.y);
        ctx.stroke();
        ctx.setLineDash([]);
        if (ghost.label) {
          ctx.fillStyle = ghost.color || "#38d9f5";
          ctx.font = '500 11px "JetBrains Mono", monospace';
          ctx.fillText(ghost.label, p2.x + 8, p2.y - 6);
        }
      }

      ctx.restore();
    }

    drawScaleBar(ctx, isDark) {
      const step = this.getGridStep();
      const px = step * this.ppm;
      const xRight = this.width - 18;
      const xLeft = xRight - px;
      const y = 24;

      ctx.save();
      ctx.strokeStyle = isDark ? "rgba(226,232,240,0.6)" : "rgba(30,41,59,0.65)";
      ctx.fillStyle = ctx.strokeStyle;
      ctx.lineWidth = 1.4;
      ctx.beginPath();
      ctx.moveTo(xLeft, y - 4);
      ctx.lineTo(xLeft, y + 4);
      ctx.moveTo(xLeft, y);
      ctx.lineTo(xRight, y);
      ctx.moveTo(xRight, y - 4);
      ctx.lineTo(xRight, y + 4);
      ctx.stroke();

      ctx.font = '10.5px "JetBrains Mono", monospace';
      ctx.textAlign = "center";
      ctx.fillText(`${step} m`, (xLeft + xRight) * 0.5, y - 6);
      ctx.restore();
    }

    /**
     * Render Spatially Bounded Electromagnetic Field Zone:
     * - Textbook lattice of ⊙ (Bz > 0) or ⊗ (Bz < 0) magnetic flux markers
     * - Electric field lines & capacitor plate bars when (Ex, Ey) != 0
     */
    drawFieldZone(ctx, fz, simTime, playing, isSelected, isDark) {
      if (!fz.enabled) return;
      const sample = fz.sampleAt(fz.x, fz.y, playing ? simTime : 0) || {
        ex: fz.ex,
        ey: fz.ey,
        bz: fz.bz,
      };
      const hasB = Math.abs(fz.bz) > 1e-4;
      const hasE = Math.hypot(fz.ex, fz.ey) > 1e-4;

      const c = this.worldToScreen(fz.x, fz.y);
      ctx.save();
      ctx.translate(c.x, c.y);
      ctx.rotate(-fz.angle);

      const wPx = fz.width * this.ppm;
      const hPx = fz.height * this.ppm;
      const rPx = fz.radius * this.ppm;

      ctx.beginPath();
      if (fz.shape === "circle") {
        ctx.arc(0, 0, rPx, 0, TWO_PI);
      } else {
        ctx.rect(-wPx * 0.5, -hPx * 0.5, wPx, hPx);
      }

      if (hasB && hasE) {
        ctx.fillStyle = isDark ? "rgba(167, 139, 250, 0.08)" : "rgba(124, 58, 237, 0.07)";
      } else if (hasB) {
        ctx.fillStyle = isDark ? "rgba(56, 217, 245, 0.065)" : "rgba(8, 145, 178, 0.065)";
      } else {
        ctx.fillStyle = isDark ? "rgba(245, 174, 82, 0.07)" : "rgba(217, 119, 6, 0.07)";
      }
      ctx.fill();

      ctx.lineWidth = isSelected ? 2.0 : 1.2;
      ctx.strokeStyle = isSelected
        ? "#ffa94d"
        : hasB
        ? isDark
          ? "rgba(56, 217, 245, 0.48)"
          : "rgba(8, 145, 178, 0.52)"
        : isDark
        ? "rgba(245, 174, 82, 0.52)"
        : "rgba(217, 119, 6, 0.55)";
      ctx.setLineDash([6, 4]);
      ctx.stroke();
      ctx.setLineDash([]);

      // Clip interior pattern cleanly to zone shape
      ctx.save();
      ctx.clip();

      const extX = fz.shape === "circle" ? rPx : wPx * 0.5;
      const extY = fz.shape === "circle" ? rPx : hPx * 0.5;

      // 1. Magnetic Bz lattice (⊙ dots for +Bz out of page, ⊗ crosses for -Bz into page)
      if (hasB) {
        const gridPx = Math.max(32, Math.min(54, this.ppm * 0.65));
        const bCol = isDark ? "rgba(56, 217, 245, 0.42)" : "rgba(8, 145, 178, 0.48)";
        ctx.strokeStyle = bCol;
        ctx.fillStyle = bCol;
        ctx.lineWidth = 1.2;

        for (let gx = -extX + gridPx * 0.5; gx <= extX - 6; gx += gridPx) {
          for (let gy = -extY + gridPx * 0.5; gy <= extY - 6; gy += gridPx) {
            if (sample.bz >= 0) {
              // ⊙ Out of page
              ctx.beginPath();
              ctx.arc(gx, gy, 4.5, 0, TWO_PI);
              ctx.stroke();
              ctx.beginPath();
              ctx.arc(gx, gy, 1.4, 0, TWO_PI);
              ctx.fill();
            } else {
              // ⊗ Into page
              ctx.beginPath();
              ctx.moveTo(gx - 3.6, gy - 3.6);
              ctx.lineTo(gx + 3.6, gy + 3.6);
              ctx.moveTo(gx + 3.6, gy - 3.6);
              ctx.lineTo(gx - 3.6, gy + 3.6);
              ctx.stroke();
            }
          }
        }
      }

      // 2. Electric Field Streamlines (Ex, Ey)
      if (hasE && Math.hypot(sample.ex, sample.ey) > 0.02) {
        // Transform world E direction into rotated zone frame
        const eLoc = Vec2.rotate({ x: sample.ex, y: sample.ey }, -fz.angle);
        const eAngScreen = Math.atan2(-eLoc.y, eLoc.x);
        const eCol = isDark ? "rgba(245, 174, 82, 0.36)" : "rgba(217, 119, 6, 0.42)";
        const step = 44;
        const cosA = Math.cos(eAngScreen);
        const sinA = Math.sin(eAngScreen);
        const perpX = -sinA;
        const perpY = cosA;
        const diag = Math.hypot(extX, extY);

        for (let s = -diag + step * 0.5; s <= diag; s += step) {
          const x1 = perpX * s - cosA * diag;
          const y1 = perpY * s - sinA * diag;
          const x2 = perpX * s + cosA * diag;
          const y2 = perpY * s + sinA * diag;
          const mx = perpX * s + cosA * 8;
          const my = perpY * s + sinA * 8;

          ctx.strokeStyle = eCol;
          ctx.lineWidth = 1.1;
          ctx.beginPath();
          ctx.moveTo(x1, y1);
          ctx.lineTo(x2, y2);
          ctx.stroke();

          ctx.fillStyle = eCol;
          ctx.beginPath();
          ctx.moveTo(mx, my);
          ctx.lineTo(mx - 6 * Math.cos(eAngScreen - 0.45), my - 6 * Math.sin(eAngScreen - 0.45));
          ctx.lineTo(mx - 6 * Math.cos(eAngScreen + 0.45), my - 6 * Math.sin(eAngScreen + 0.45));
          ctx.closePath();
          ctx.fill();
        }
      }

      ctx.restore();

      // Zone Header Label
      const parts = [];
      if (hasB) parts.push(`${fz.bz >= 0 ? "⊙" : "⊗"}B=${fz.bz.toFixed(2)}T`);
      if (hasE) {
        const eMag = Math.hypot(fz.ex, fz.ey);
        parts.push(
          fz.waveform === "sine"
            ? `E~=${eMag.toFixed(1)}cos(2π·${fz.freq}t)`
            : `E=${eMag.toFixed(1)}N/C`
        );
      }
      ctx.font = '500 10px "JetBrains Mono", monospace';
      ctx.fillStyle = isSelected
        ? "#ffa94d"
        : isDark
        ? "rgba(226, 232, 240, 0.78)"
        : "rgba(15, 23, 42, 0.78)";
      const labelText = `${fz.name} [${parts.join(" ")}]`;
      const textW = ctx.measureText(labelText).width;
      if (fz.shape !== "circle" && textW > wPx - 4) {
        // Narrow zone (e.g. cyclotron AC gap): place label centered BELOW the zone to avoid
        // colliding with neighbouring zone headers.
        ctx.textAlign = "center";
        ctx.fillText(labelText, 0, hPx * 0.5 + 14);
        ctx.textAlign = "left";
      } else {
        const labelY = fz.shape === "circle" ? -rPx - 6 : -hPx * 0.5 - 6;
        ctx.fillText(labelText, -extX + 2, labelY);
      }

      ctx.restore();
    }

    drawSphericalLensBody(ctx, body, isSelected, isHover, isDark) {
      const spec = Physika.OpticsEngine.getLensSpec(body);
      const center = this.worldToScreen(body.x, body.y);
      const ppm = this.ppm;

      ctx.save();
      ctx.translate(center.x, center.y);
      ctx.rotate(-body.angle);

      const halfHPx = spec.halfH * ppm;
      const RPx = spec.R * ppm;
      const steps = 28;
      ctx.beginPath();

      if (spec.kind === "biconvex") {
        for (let i = 0; i <= steps; i++) {
          const u = -1 + (2 * i) / steps;
          const ly = u * spec.halfH;
          const lx = spec.cxR + Math.sqrt(Math.max(0, spec.R * spec.R - ly * ly));
          const sx = lx * ppm;
          const sy = -ly * ppm;
          if (i === 0) ctx.moveTo(sx, sy);
          else ctx.lineTo(sx, sy);
        }
        for (let i = steps; i >= 0; i--) {
          const u = -1 + (2 * i) / steps;
          const ly = u * spec.halfH;
          const lx = spec.cxL - Math.sqrt(Math.max(0, spec.R * spec.R - ly * ly));
          ctx.lineTo(lx * ppm, -ly * ppm);
        }
        ctx.closePath();
      } else if (spec.kind === "planoconvex") {
        ctx.moveTo(spec.xFlat * ppm, halfHPx);
        ctx.lineTo(spec.xFlat * ppm, -halfHPx);
        for (let i = steps; i >= 0; i--) {
          const u = -1 + (2 * i) / steps;
          const ly = u * spec.halfH;
          const lx = spec.cxR + Math.sqrt(Math.max(0, spec.R * spec.R - ly * ly));
          ctx.lineTo(lx * ppm, -ly * ppm);
        }
        ctx.closePath();
      } else {
        for (let i = 0; i <= steps; i++) {
          const u = -1 + (2 * i) / steps;
          const ly = u * spec.halfH;
          const lx = spec.cxR - Math.sqrt(Math.max(0, spec.R * spec.R - ly * ly));
          const sx = lx * ppm;
          const sy = -ly * ppm;
          if (i === 0) ctx.moveTo(sx, sy);
          else ctx.lineTo(sx, sy);
        }
        for (let i = steps; i >= 0; i--) {
          const u = -1 + (2 * i) / steps;
          const ly = u * spec.halfH;
          const lx = spec.cxL + Math.sqrt(Math.max(0, spec.R * spec.R - ly * ly));
          ctx.lineTo(lx * ppm, -ly * ppm);
        }
        ctx.closePath();
      }

      const grad = ctx.createLinearGradient(0, -halfHPx, 0, halfHPx);
      grad.addColorStop(0, isDark ? "rgba(186, 230, 253, 0.34)" : "rgba(56, 189, 248, 0.28)");
      grad.addColorStop(0.5, isDark ? "rgba(125, 211, 252, 0.16)" : "rgba(14, 165, 233, 0.14)");
      grad.addColorStop(1, isDark ? "rgba(186, 230, 253, 0.30)" : "rgba(56, 189, 248, 0.24)");
      ctx.fillStyle = grad;
      ctx.fill();

      ctx.shadowBlur = 0;
      ctx.lineWidth = isSelected ? 2.2 : isHover ? 1.8 : 1.5;
      ctx.strokeStyle = isSelected
        ? "#ffa94d"
        : isDark
        ? "rgba(125, 211, 252, 0.9)"
        : "rgba(2, 132, 199, 0.85)";
      ctx.stroke();

      ctx.strokeStyle = isDark ? "rgba(148, 168, 200, 0.22)" : "rgba(51, 65, 85, 0.24)";
      ctx.lineWidth = 1;
      ctx.setLineDash([4, 4]);
      ctx.beginPath();
      ctx.moveTo(-RPx * 1.1, 0);
      ctx.lineTo(RPx * 1.1, 0);
      ctx.stroke();
      ctx.setLineDash([]);

      ctx.restore();
    }

    drawLennardJonesBonds(ctx, world, isDark) {
      const sig = Math.max(0.12, world.ljSigma);
      const bondMax = 1.38 * sig;
      const bondMax2 = bondMax * bondMax;
      const rEq = 1.12246 * sig;
      const bodies = world.bodies;
      ctx.save();
      ctx.lineWidth = 1.35;
      for (let i = 0; i < bodies.length; i++) {
        const a = bodies[i];
        if (a.shape !== "particle") continue;
        for (let j = i + 1; j < bodies.length; j++) {
          const b = bodies[j];
          if (b.shape !== "particle") continue;
          const dx = b.x - a.x;
          const dy = b.y - a.y;
          const d2 = dx * dx + dy * dy;
          if (d2 > bondMax2) continue;
          const d = Math.sqrt(d2);
          const alpha = Math.max(0.08, 1 - (d - rEq) / Math.max(0.05, bondMax - rEq)) * 0.55;
          const sa = this.worldToScreen(a.x, a.y);
          const sb = this.worldToScreen(b.x, b.y);
          ctx.strokeStyle =
            d < rEq * 0.97
              ? `rgba(251, 113, 133, ${Math.min(0.75, alpha)})`
              : isDark
              ? `rgba(56, 217, 245, ${Math.min(0.65, alpha)})`
              : `rgba(2, 132, 199, ${Math.min(0.65, alpha)})`;
          ctx.beginPath();
          ctx.moveTo(sa.x, sa.y);
          ctx.lineTo(sb.x, sb.y);
          ctx.stroke();
        }
      }
      ctx.restore();
    }

    drawWavefrontsAndInterference(ctx, world, isDark) {
      const emitters = [];
      for (let i = 0; i < world.bodies.length; i++) {
        if (world.bodies[i].waveEmitter) emitters.push(world.bodies[i]);
      }
      if (emitters.length === 0) return;

      ctx.save();

      if (emitters.length >= 2) {
        const c0 = emitters[0].waveSpeed || 3.0;
        const slowCoherent = emitters.every(
          (e) => Math.hypot(e.vx, e.vy) < 0.25 * c0
        );
        if (slowCoherent) {
          if (!this._waveCanvas) {
            this._waveCanvas = document.createElement("canvas");
          }
          const gw = 160;
          const gh = 100;
          if (this._waveCanvas.width !== gw || this._waveCanvas.height !== gh) {
            this._waveCanvas.width = gw;
            this._waveCanvas.height = gh;
            this._waveImgData = this._waveCanvas
              .getContext("2d")
              .createImageData(gw, gh);
          }
          const wctx = this._waveCanvas.getContext("2d");
          const data = this._waveImgData.data;
          const t = world.time;
          const nEm = emitters.length;

          for (let py = 0; py < gh; py++) {
            const sy = ((py + 0.5) / gh) * this.height;
            const wy = this.camY + (this.height * 0.5 - sy) / this.ppm;
            for (let px = 0; px < gw; px++) {
              const sx = ((px + 0.5) / gw) * this.width;
              const wx = this.camX + (sx - this.width * 0.5) / this.ppm;

              let sumPsi = 0;
              for (let k = 0; k < nEm; k++) {
                const em = emitters[k];
                const r = Math.hypot(wx - em.x, wy - em.y);
                const cw = em.waveSpeed || 3.0;
                const fw = em.waveFreq || 2.0;
                const kWave = (TWO_PI * fw) / cw;
                const ph = ((em.wavePhaseDeg || 0) * Math.PI) / 180;
                const atten = 1 / Math.sqrt(0.35 + r * 0.45);
                sumPsi += atten * Math.cos(kWave * r - TWO_PI * fw * t + ph);
              }
              const norm = sumPsi / nEm;
              const idx = (py * gw + px) * 4;
              const amp = Math.min(1, Math.abs(norm));
              if (norm >= 0) {
                data[idx] = 56;
                data[idx + 1] = 217;
                data[idx + 2] = 245;
              } else {
                data[idx] = 129;
                data[idx + 1] = 140;
                data[idx + 2] = 248;
              }
              data[idx + 3] = Math.round(amp * amp * (isDark ? 88 : 68));
            }
          }
          wctx.putImageData(this._waveImgData, 0, 0);
          ctx.imageSmoothingEnabled = true;
          ctx.drawImage(this._waveCanvas, 0, 0, this.width, this.height);
        }
      }

      for (let i = 0; i < emitters.length; i++) {
        const em = emitters[i];
        const cw = Math.max(0.4, em.waveSpeed || 3.0);
        const maxR = 14.5;
        for (let k = 0; k < em.waveFronts.length; k++) {
          const wf = em.waveFronts[k];
          const age = world.time - wf.tEmit;
          if (age <= 0) continue;
          const rWorld = cw * age;
          if (rWorld > maxR) continue;
          const fade = Math.max(0, 1 - rWorld / maxR);
          const sc = this.worldToScreen(wf.x, wf.y);
          ctx.strokeStyle = hexToRgba(
            em.color || "#38d9f5",
            fade * fade * (isDark ? 0.56 : 0.5)
          );
          ctx.lineWidth = 1.25;
          ctx.beginPath();
          ctx.arc(sc.x, sc.y, rWorld * this.ppm, 0, TWO_PI);
          ctx.stroke();
        }

        const vMag = Math.hypot(em.vx, em.vy);
        const mach = vMag / cw;
        if (mach > 1.02 && em.waveFronts.length >= 3) {
          const halfAngle = Math.asin(Math.min(1, 1 / mach));
          const vAng = Math.atan2(em.vy, em.vx);
          const backAng = vAng + Math.PI;
          const tailLen = Math.min(12.0, vMag * Math.min(world.time, 3.5));
          const pHead = this.worldToScreen(em.x, em.y);

          ctx.strokeStyle = isDark
            ? "rgba(251, 113, 133, 0.88)"
            : "rgba(225, 29, 72, 0.82)";
          ctx.lineWidth = 1.8;
          ctx.setLineDash([7, 4]);
          for (const sgn of [-1, 1]) {
            const ang = backAng + sgn * halfAngle;
            const pTail = this.worldToScreen(
              em.x + Math.cos(ang) * tailLen,
              em.y + Math.sin(ang) * tailLen
            );
            ctx.beginPath();
            ctx.moveTo(pHead.x, pHead.y);
            ctx.lineTo(pTail.x, pTail.y);
            ctx.stroke();
          }
          ctx.setLineDash([]);

          ctx.font = '600 10.5px "JetBrains Mono", monospace';
          ctx.fillStyle = isDark ? "#fb7185" : "#e11d48";
          ctx.fillText(
            `Mach ${mach.toFixed(2)} · μ=${((halfAngle * 180) / Math.PI).toFixed(1)}°`,
            pHead.x + 10,
            pHead.y - 12
          );
        } else if (vMag > 0.15) {
          const pHead = this.worldToScreen(em.x, em.y);
          ctx.font = '500 10px "JetBrains Mono", monospace';
          ctx.fillStyle = isDark ? "rgba(56,217,245,0.85)" : "#0284c7";
          ctx.fillText(`M=${mach.toFixed(2)}`, pHead.x + 10, pHead.y - 10);
        }
      }

      ctx.restore();
    }

    drawOpticalRaysAndSources(ctx, world, editorState, isDark) {
      if (!Physika.OpticsEngine) return;
      const segs = Physika.OpticsEngine.traceWorldRays(world, 30.0);

      ctx.save();
      if (isDark) ctx.globalCompositeOperation = "lighter";
      ctx.lineCap = "round";

      for (let i = 0; i < segs.length; i++) {
        const s = segs[i];
        const p1 = this.worldToScreen(s.x1, s.y1);
        const p2 = this.worldToScreen(s.x2, s.y2);

        const alphaGlow = Math.min(0.32, s.intensity * (s.isWhiteCore ? 0.18 : 0.26));
        ctx.strokeStyle = hexToRgba(s.color, alphaGlow);
        ctx.lineWidth = s.isWhiteCore ? 4.8 : 4.2;
        ctx.beginPath();
        ctx.moveTo(p1.x, p1.y);
        ctx.lineTo(p2.x, p2.y);
        ctx.stroke();

        const alphaCore = Math.min(0.96, s.intensity * (s.isWhiteCore ? 0.42 : 0.92));
        ctx.strokeStyle = hexToRgba(s.color, alphaCore);
        ctx.lineWidth = s.isWhiteCore ? 1.8 : 1.55;
        ctx.beginPath();
        ctx.moveTo(p1.x, p1.y);
        ctx.lineTo(p2.x, p2.y);
        ctx.stroke();
      }
      ctx.restore();

      for (let i = 0; i < world.raySources.length; i++) {
        const rs = world.raySources[i];
        const isSel =
          editorState.selection?.kind === "ray" &&
          editorState.selection.id === rs.id;
        const p = this.worldToScreen(rs.x, rs.y);

        ctx.save();
        ctx.translate(p.x, p.y);
        ctx.rotate(-rs.angle);

        const hw = 14;
        const hh = rs.mode === "parallel" ? Math.max(9, Math.min(44, rs.spread * this.ppm * 0.5)) : 8;
        ctx.fillStyle = isDark ? "#182232" : "#334155";
        ctx.strokeStyle = isSel
          ? "#ffa94d"
          : rs.mode === "white"
          ? "#fde68a"
          : Physika.OpticsEngine.wavelengthToHex(rs.wavelengthNm);
        ctx.lineWidth = isSel ? 2.2 : 1.5;

        ctx.beginPath();
        ctx.roundRect(-hw * 1.4, -hh, hw * 1.4, hh * 2, 3);
        ctx.fill();
        ctx.stroke();

        ctx.fillStyle = ctx.strokeStyle;
        ctx.fillRect(-2, -hh + 2, 2.5, hh * 2 - 4);
        ctx.restore();

        ctx.save();
        ctx.font = '500 10px "JetBrains Mono", monospace';
        ctx.fillStyle = isSel
          ? "#ffa94d"
          : isDark
          ? "rgba(226, 232, 240, 0.8)"
          : "rgba(15, 23, 42, 0.8)";
        ctx.fillText(rs.name, p.x - 18, p.y - hh - 6);
        ctx.restore();
      }
    }
  }

  Physika.ViewportRenderer = ViewportRenderer;
})();
