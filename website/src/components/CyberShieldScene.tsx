import { useEffect, useRef, useState } from "react";
import * as THREE from "three";

export type ThemeId = "cyber" | "minimal-dark" | "minimal-light";
export type AccentId = "red" | "cyan" | "violet";
export type MotionId = "full" | "reduced";

interface CyberShieldSceneProps {
  theme: ThemeId;
  accent: AccentId;
  motion: MotionId;
  statusLabel: string;
}

const PALETTES: Record<
  string,
  { primary: number; secondary: number; core: number; particle: number; ringOpacity: number }
> = {
  "cyber-red": {
    primary: 0xff1f4b,
    secondary: 0x00e5ff,
    core: 0xff4d73,
    particle: 0x00e5ff,
    ringOpacity: 0.72,
  },
  "cyber-cyan": {
    primary: 0x00e5ff,
    secondary: 0xa855f7,
    core: 0x5df0ff,
    particle: 0xa855f7,
    ringOpacity: 0.76,
  },
  "cyber-violet": {
    primary: 0xa855f7,
    secondary: 0x00e5ff,
    core: 0xd8b4fe,
    particle: 0x00e5ff,
    ringOpacity: 0.76,
  },
  "minimal-dark": {
    primary: 0x5e9eff,
    secondary: 0x94a3b8,
    core: 0x5e9eff,
    particle: 0x8cbaff,
    ringOpacity: 0.34,
  },
  "minimal-light": {
    primary: 0x0071e3,
    secondary: 0x64748b,
    core: 0x0071e3,
    particle: 0x2f8fff,
    ringOpacity: 0.28,
  },
};

function getPalette(theme: ThemeId, accent: AccentId) {
  if (theme === "cyber") {
    return PALETTES[`cyber-${accent}`] ?? PALETTES["cyber-red"];
  }
  return PALETTES[theme];
}

function buildShieldShape(scale: number): THREE.Shape {
  const s = new THREE.Shape();
  s.moveTo(0, 1.48 * scale);
  s.lineTo(1.16 * scale, 0.94 * scale);
  s.lineTo(1.16 * scale, 0.08 * scale);
  s.bezierCurveTo(
    1.16 * scale,
    -0.78 * scale,
    0.58 * scale,
    -1.26 * scale,
    0,
    -1.56 * scale,
  );
  s.bezierCurveTo(
    -0.58 * scale,
    -1.26 * scale,
    -1.16 * scale,
    -0.78 * scale,
    -1.16 * scale,
    0.08 * scale,
  );
  s.lineTo(-1.16 * scale, 0.94 * scale);
  s.closePath();
  return s;
}

export function CyberShieldScene({
  theme,
  accent,
  motion,
  statusLabel,
}: CyberShieldSceneProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [webglFailed, setWebglFailed] = useState(false);

  const paletteRef = useRef(getPalette(theme, accent));
  const motionRef = useRef<MotionId>(motion);
  const themeRef = useRef<ThemeId>(theme);

  const matsRef = useRef<{
    shieldWire?: THREE.LineBasicMaterial;
    shieldInnerWire?: THREE.LineBasicMaterial;
    shieldFill?: THREE.MeshBasicMaterial;
    coreWire?: THREE.MeshBasicMaterial;
    coreInner?: THREE.MeshBasicMaterial;
    ringA?: THREE.MeshBasicMaterial;
    ringB?: THREE.MeshBasicMaterial;
    ringC?: THREE.LineBasicMaterial;
    particles?: THREE.PointsMaterial;
    check?: THREE.MeshBasicMaterial;
    nodes?: THREE.MeshBasicMaterial;
  }>({});

  useEffect(() => {
    paletteRef.current = getPalette(theme, accent);
    motionRef.current = motion;
    themeRef.current = theme;

    const p = paletteRef.current;
    const m = matsRef.current;
    if (m.shieldWire) m.shieldWire.color.setHex(p.primary);
    if (m.shieldInnerWire) m.shieldInnerWire.color.setHex(p.secondary);
    if (m.shieldFill) {
      m.shieldFill.color.setHex(p.primary);
      m.shieldFill.opacity = theme === "cyber" ? 0.11 : 0.06;
    }
    if (m.coreWire) m.coreWire.color.setHex(p.secondary);
    if (m.coreInner) m.coreInner.color.setHex(p.core);
    if (m.ringA) {
      m.ringA.color.setHex(p.primary);
      m.ringA.opacity = p.ringOpacity;
    }
    if (m.ringB) {
      m.ringB.color.setHex(p.secondary);
      m.ringB.opacity = p.ringOpacity * 0.78;
    }
    if (m.ringC) {
      m.ringC.color.setHex(p.primary);
      m.ringC.opacity = p.ringOpacity * 0.55;
    }
    if (m.particles) {
      m.particles.color.setHex(p.particle);
      m.particles.opacity = theme === "cyber" ? 0.78 : 0.36;
    }
    if (m.check) m.check.color.setHex(p.secondary);
    if (m.nodes) m.nodes.color.setHex(p.secondary);
  }, [theme, accent, motion]);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({
        antialias: true,
        alpha: true,
        powerPreference: "high-performance",
      });
    } catch {
      setWebglFailed(true);
      return;
    }

    const width = Math.max(container.clientWidth, 280);
    const height = Math.max(container.clientHeight, 280);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    renderer.setSize(width, height);
    renderer.setClearColor(0x000000, 0);
    container.innerHTML = "";
    container.appendChild(renderer.domElement);

    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(42, width / height, 0.1, 100);
    camera.position.set(0, 0.15, 6.2);

    const p = paletteRef.current;

    const rootGroup = new THREE.Group();
    scene.add(rootGroup);

    // Outer extruded shield frame (subtle translucent fill + crisp neon edges)
    const shieldShape = buildShieldShape(1.0);
    const shieldGeo = new THREE.ExtrudeGeometry(shieldShape, {
      depth: 0.16,
      bevelEnabled: true,
      bevelThickness: 0.04,
      bevelSize: 0.04,
      bevelSegments: 2,
    });
    shieldGeo.center();

    const shieldFillMat = new THREE.MeshBasicMaterial({
      color: p.primary,
      transparent: true,
      opacity: themeRef.current === "cyber" ? 0.11 : 0.06,
      depthWrite: false,
      side: THREE.DoubleSide,
    });
    const shieldFillMesh = new THREE.Mesh(shieldGeo, shieldFillMat);
    rootGroup.add(shieldFillMesh);

    const shieldEdges = new THREE.EdgesGeometry(shieldGeo, 20);
    const shieldWireMat = new THREE.LineBasicMaterial({
      color: p.primary,
      transparent: true,
      opacity: 0.92,
    });
    rootGroup.add(new THREE.LineSegments(shieldEdges, shieldWireMat));

    // Inner contour shield outline
    const innerPts = buildShieldShape(0.76).getPoints(48);
    const innerLineGeo = new THREE.BufferGeometry().setFromPoints(
      innerPts.map((pt) => new THREE.Vector3(pt.x, pt.y + 0.04, 0.15)),
    );
    const shieldInnerWireMat = new THREE.LineBasicMaterial({
      color: p.secondary,
      transparent: true,
      opacity: 0.72,
    });
    const innerFront = new THREE.LineLoop(innerLineGeo, shieldInnerWireMat);
    const innerBack = innerFront.clone();
    innerBack.position.z = -0.3;
    rootGroup.add(innerFront, innerBack);

    // Rotating inner icosahedron energy core
    const coreGroup = new THREE.Group();
    const coreGeo = new THREE.IcosahedronGeometry(0.62, 1);
    const coreWireMat = new THREE.MeshBasicMaterial({
      color: p.secondary,
      wireframe: true,
      transparent: true,
      opacity: 0.36,
    });
    const coreMesh = new THREE.Mesh(coreGeo, coreWireMat);

    const coreInnerGeo = new THREE.OctahedronGeometry(0.32, 0);
    const coreInnerMat = new THREE.MeshBasicMaterial({
      color: p.core,
      wireframe: true,
      transparent: true,
      opacity: 0.78,
    });
    const coreInnerMesh = new THREE.Mesh(coreInnerGeo, coreInnerMat);
    coreGroup.add(coreMesh, coreInnerMesh);
    rootGroup.add(coreGroup);

    // Crisp 3D checkmark bar inside shield
    const checkShape = new THREE.Shape();
    checkShape.moveTo(-0.42, 0.0);
    checkShape.lineTo(-0.1, -0.32);
    checkShape.lineTo(0.46, 0.34);
    checkShape.lineTo(0.33, 0.46);
    checkShape.lineTo(-0.1, -0.06);
    checkShape.lineTo(-0.29, 0.13);
    checkShape.closePath();
    const checkGeo = new THREE.ExtrudeGeometry(checkShape, {
      depth: 0.05,
      bevelEnabled: false,
    });
    checkGeo.center();
    const checkMat = new THREE.MeshBasicMaterial({
      color: p.secondary,
      transparent: true,
      opacity: 0.94,
    });
    const checkMesh = new THREE.Mesh(checkGeo, checkMat);
    checkMesh.position.set(0.02, 0.06, 0.18);
    rootGroup.add(checkMesh);

    // Orbital telemetry rings
    const ringAGeo = new THREE.TorusGeometry(2.02, 0.014, 12, 120);
    const ringAMat = new THREE.MeshBasicMaterial({
      color: p.primary,
      transparent: true,
      opacity: p.ringOpacity,
    });
    const ringA = new THREE.Mesh(ringAGeo, ringAMat);
    ringA.rotation.x = Math.PI * 0.36;
    ringA.rotation.y = Math.PI * 0.12;
    scene.add(ringA);

    const ringBGeo = new THREE.TorusGeometry(2.38, 0.011, 10, 120);
    const ringBMat = new THREE.MeshBasicMaterial({
      color: p.secondary,
      transparent: true,
      opacity: p.ringOpacity * 0.78,
    });
    const ringB = new THREE.Mesh(ringBGeo, ringBMat);
    ringB.rotation.x = -Math.PI * 0.32;
    ringB.rotation.y = Math.PI * 0.25;
    scene.add(ringB);

    // Dashed tick ring
    const tickPoints: THREE.Vector3[] = [];
    const segments = 48;
    const radius = 2.66;
    for (let i = 0; i < segments; i++) {
      const a0 = (i / segments) * Math.PI * 2;
      const a1 = ((i + 0.45) / segments) * Math.PI * 2;
      tickPoints.push(
        new THREE.Vector3(Math.cos(a0) * radius, Math.sin(a0) * radius, 0),
        new THREE.Vector3(Math.cos(a1) * radius, Math.sin(a1) * radius, 0),
      );
    }
    const tickGeo = new THREE.BufferGeometry().setFromPoints(tickPoints);
    const ringCMat = new THREE.LineBasicMaterial({
      color: p.primary,
      transparent: true,
      opacity: p.ringOpacity * 0.55,
    });
    const ringC = new THREE.LineSegments(tickGeo, ringCMat);
    ringC.rotation.x = Math.PI * 0.08;
    scene.add(ringC);

    // Orbiting telemetry node beads
    const nodeGeo = new THREE.OctahedronGeometry(0.065, 0);
    const nodeMat = new THREE.MeshBasicMaterial({
      color: p.secondary,
      transparent: true,
      opacity: 0.95,
    });
    const node1 = new THREE.Mesh(nodeGeo, nodeMat);
    node1.position.set(2.02, 0, 0);
    ringA.add(node1);

    const node2 = new THREE.Mesh(nodeGeo, nodeMat);
    node2.position.set(-2.38, 0, 0);
    ringB.add(node2);

    const node3 = new THREE.Mesh(nodeGeo, nodeMat);
    node3.position.set(0, 2.38, 0);
    ringB.add(node3);

    // Ambient floating particle field
    const particleCount = 170;
    const positions = new Float32Array(particleCount * 3);
    for (let i = 0; i < particleCount; i++) {
      const r = 1.9 + Math.random() * 2.8;
      const theta = Math.random() * Math.PI * 2;
      const phi = Math.acos(2 * Math.random() - 1);
      positions[i * 3] = r * Math.sin(phi) * Math.cos(theta);
      positions[i * 3 + 1] = r * Math.sin(phi) * Math.sin(theta) * 0.86;
      positions[i * 3 + 2] = r * Math.cos(phi) * 0.72;
    }
    const particleGeo = new THREE.BufferGeometry();
    particleGeo.setAttribute("position", new THREE.BufferAttribute(positions, 3));
    const particleMat = new THREE.PointsMaterial({
      color: p.particle,
      size: 0.045,
      transparent: true,
      opacity: themeRef.current === "cyber" ? 0.78 : 0.36,
      depthWrite: false,
      sizeAttenuation: true,
    });
    const particles = new THREE.Points(particleGeo, particleMat);
    scene.add(particles);

    matsRef.current = {
      shieldWire: shieldWireMat,
      shieldInnerWire: shieldInnerWireMat,
      shieldFill: shieldFillMat,
      coreWire: coreWireMat,
      coreInner: coreInnerMat,
      ringA: ringAMat,
      ringB: ringBMat,
      ringC: ringCMat,
      particles: particleMat,
      check: checkMat,
      nodes: nodeMat,
    };

    const pointer = { x: 0, y: 0, tx: 0, ty: 0 };
    const onPointerMove = (e: PointerEvent) => {
      const rect = container.getBoundingClientRect();
      if (!rect.width || !rect.height) return;
      const nx = ((e.clientX - rect.left) / rect.width) * 2 - 1;
      const ny = ((e.clientY - rect.top) / rect.height) * 2 - 1;
      pointer.tx = THREE.MathUtils.clamp(nx, -1, 1);
      pointer.ty = THREE.MathUtils.clamp(ny, -1, 1);
    };
    window.addEventListener("pointermove", onPointerMove, { passive: true });

    const resizeObserver = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const w = Math.max(Math.floor(entry.contentRect.width), 200);
        const h = Math.max(Math.floor(entry.contentRect.height), 200);
        camera.aspect = w / h;
        camera.updateProjectionMatrix();
        renderer.setSize(w, h);
      }
    });
    resizeObserver.observe(container);

    const clock = new THREE.Clock();
    let elapsed = 0;
    let rafId = 0;

    const animate = () => {
      rafId = requestAnimationFrame(animate);
      const dt = Math.min(clock.getDelta(), 0.05);
      const isReduced = motionRef.current === "reduced";

      if (!isReduced) {
        elapsed += dt;
        const speed = themeRef.current === "cyber" ? 1 : 0.35;

        pointer.x += (pointer.tx - pointer.x) * 0.04;
        pointer.y += (pointer.ty - pointer.y) * 0.04;

        rootGroup.rotation.y = Math.sin(elapsed * 0.65 * speed) * 0.28 + pointer.x * 0.24;
        rootGroup.rotation.x = Math.cos(elapsed * 0.45 * speed) * 0.09 + pointer.y * 0.14;
        rootGroup.position.y = Math.sin(elapsed * 1.15 * speed) * 0.1;

        coreMesh.rotation.x += dt * 0.38 * speed;
        coreMesh.rotation.y += dt * 0.55 * speed;
        coreInnerMesh.rotation.x -= dt * 0.72 * speed;
        coreInnerMesh.rotation.z += dt * 0.48 * speed;

        const pulse = 1 + Math.sin(elapsed * 2.1 * speed) * 0.04;
        coreGroup.scale.setScalar(pulse);

        ringA.rotation.z += dt * 0.34 * speed;
        ringB.rotation.z -= dt * 0.25 * speed;
        ringB.rotation.y = Math.PI * 0.25 + Math.sin(elapsed * 0.4 * speed) * 0.12;
        ringC.rotation.z += dt * 0.1 * speed;

        particles.rotation.y += dt * 0.05 * speed;
        particles.rotation.x = Math.sin(elapsed * 0.22 * speed) * 0.08;
      }

      renderer.render(scene, camera);
    };

    // Initial crisp frame
    renderer.render(scene, camera);
    animate();

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener("pointermove", onPointerMove);
      resizeObserver.disconnect();

      shieldGeo.dispose();
      shieldEdges.dispose();
      innerLineGeo.dispose();
      coreGeo.dispose();
      coreInnerGeo.dispose();
      checkGeo.dispose();
      ringAGeo.dispose();
      ringBGeo.dispose();
      tickGeo.dispose();
      nodeGeo.dispose();
      particleGeo.dispose();

      shieldFillMat.dispose();
      shieldWireMat.dispose();
      shieldInnerWireMat.dispose();
      coreWireMat.dispose();
      coreInnerMat.dispose();
      checkMat.dispose();
      ringAMat.dispose();
      ringBMat.dispose();
      ringCMat.dispose();
      nodeMat.dispose();
      particleMat.dispose();

      renderer.dispose();
    };
  }, []);

  return (
    <div className="shield-stage">
      <div className="shield-glow-halo" aria-hidden="true" />
      {webglFailed ? (
        <div className="shield-fallback" aria-hidden="true">
          <div className="shield-fallback-ring ring-outer" />
          <div className="shield-fallback-ring ring-inner" />
          <div className="shield-fallback-hex">AC</div>
        </div>
      ) : (
        <div ref={containerRef} className="shield-canvas-host" />
      )}
      <div className="shield-hud-tag tag-top-left">
        <span className="hud-dot" />
        <span>{statusLabel}</span>
      </div>
      <div className="shield-hud-tag tag-bottom-right">
        <span>ED25519 · WINVERIFYTRUST · RUST</span>
      </div>
    </div>
  );
}
