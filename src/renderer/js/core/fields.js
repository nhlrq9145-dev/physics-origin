(function () {
  "use strict";

  const Physika = (window.Physika = window.Physika || {});
  const { Vec2 } = Physika;

  let nextFieldId = 1;

  /**
   * Spatially Bounded Electromagnetic Field Region (有界电场 / 匀强磁场 / 正交复合场 / 交变加速场)
   */
  class FieldZone {
    constructor(opts = {}) {
      this.id = opts.id || nextFieldId++;
      if (this.id >= nextFieldId) nextFieldId = this.id + 1;

      this.name = opts.name || `电磁场区_${this.id}`;
      this.shape = opts.shape || "rect"; // 'rect' | 'circle'
      this.x = opts.x ?? 0;
      this.y = opts.y ?? 2.4;
      this.width = Math.max(0.2, opts.width ?? 3.6);
      this.height = Math.max(0.2, opts.height ?? 2.8);
      this.radius = Math.max(0.2, opts.radius ?? 1.8);
      this.angle = opts.angle ?? 0;

      // Electric field E (N/C = V/m) & Perpendicular Magnetic field Bz (T, + out of page ⊙, - into page ⊗)
      this.ex = opts.ex ?? 0.0;
      this.ey = opts.ey ?? 0.0;
      this.bz = opts.bz ?? 1.0;
      // Optional spatial magnetic gradient dBz/dx, dBz/dy (T/m) for ∇B drift & magnetic mirrors
      this.gradBx = opts.gradBx ?? 0.0;
      this.gradBy = opts.gradBy ?? 0.0;

      // Optional AC sinusoidal modulation (e.g. Lawrence Cyclotron accelerating gap!)
      this.waveform = opts.waveform || "constant"; // 'constant' | 'sine'
      this.freq = opts.freq ?? 1.0; // Hz
      this.phaseDeg = opts.phaseDeg ?? 0.0;
      this.enabled = opts.enabled !== false;
    }

    containsPoint(wx, wy) {
      if (!this.enabled) return false;
      const dx = wx - this.x;
      const dy = wy - this.y;
      if (this.shape === "circle") {
        return dx * dx + dy * dy <= this.radius * this.radius;
      }
      const c = Math.cos(-this.angle);
      const s = Math.sin(-this.angle);
      const lx = dx * c - dy * s;
      const ly = dx * s + dy * c;
      return Math.abs(lx) <= this.width * 0.5 && Math.abs(ly) <= this.height * 0.5;
    }

    /**
     * Evaluate active (Ex, Ey, Bz) at world point (wx, wy) and time t.
     */
    sampleAt(wx, wy, evalTime = 0) {
      if (!this.containsPoint(wx, wy)) return null;
      let mod = 1.0;
      if (this.waveform === "sine") {
        const ph = ((this.phaseDeg || 0) * Math.PI) / 180;
        mod = Math.cos(Math.PI * 2 * (this.freq || 1.0) * evalTime + ph);
      }
      let bzBase = this.bz;
      if (this.gradBx !== 0 || this.gradBy !== 0) {
        const dx = wx - this.x;
        const dy = wy - this.y;
        const c = Math.cos(-this.angle);
        const s = Math.sin(-this.angle);
        const lx = dx * c - dy * s;
        const ly = dx * s + dy * c;
        bzBase += this.gradBx * lx + this.gradBy * ly;
      }
      return {
        ex: this.ex * mod,
        ey: this.ey * mod,
        bz: bzBase * (this.waveform === "sine" && this.ex === 0 && this.ey === 0 ? mod : 1.0),
      };
    }

    serialize() {
      return {
        id: this.id,
        name: this.name,
        shape: this.shape,
        x: this.x,
        y: this.y,
        width: this.width,
        height: this.height,
        radius: this.radius,
        angle: this.angle,
        ex: this.ex,
        ey: this.ey,
        bz: this.bz,
        gradBx: this.gradBx,
        gradBy: this.gradBy,
        waveform: this.waveform,
        freq: this.freq,
        phaseDeg: this.phaseDeg,
        enabled: this.enabled,
      };
    }
  }

  Physika.FieldZone = FieldZone;
})();
