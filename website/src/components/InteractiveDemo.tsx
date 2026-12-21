import { useEffect, useRef, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  Play,
  RotateCcw,
  ShieldCheck,
  Terminal,
} from "lucide-react";
import type { SiteCopy } from "../i18n";

type DemoState = "idle" | "hung" | "checking" | "safe" | "recovered";

interface InteractiveDemoProps {
  copy: SiteCopy["caseStudy"];
}

export function InteractiveDemo({ copy }: InteractiveDemoProps) {
  const [state, setState] = useState<DemoState>("idle");
  const [logs, setLogs] = useState<string[]>([copy.demoLogInit]);
  const [loopCount, setLoopCount] = useState(0);
  const [checkedIdx, setCheckedIdx] = useState(-1);
  const timersRef = useRef<number[]>([]);

  const clearTimers = () => {
    for (const id of timersRef.current) {
      window.clearTimeout(id);
    }
    timersRef.current = [];
  };

  useEffect(() => {
    return clearTimers;
  }, []);

  useEffect(() => {
    if (state === "idle") {
      setLogs([copy.demoLogInit]);
    }
  }, [copy.demoLogInit, state]);

  const schedule = (fn: () => void, ms: number) => {
    const id = window.setTimeout(fn, ms);
    timersRef.current.push(id);
  };

  const handleSimulate = () => {
    clearTimers();
    setState("hung");
    setCheckedIdx(-1);
    setLoopCount(19774);
    setLogs([copy.demoLogHung[0]]);
    copy.demoLogHung.slice(1).forEach((line, idx) => {
      schedule(() => {
        setLogs((prev) => [...prev, line]);
      }, (idx + 1) * 320);
    });
  };

  const handleRestart = () => {
    if (state !== "hung") return;
    clearTimers();
    setState("checking");
    setCheckedIdx(0);
    setLogs((prev) => [...prev, copy.demoLogRecover[0]]);

    copy.demoGuards.forEach((_, idx) => {
      schedule(() => {
        setCheckedIdx(idx);
      }, idx * 240);
    });

    schedule(() => {
      setState("safe");
      setLogs((prev) => [...prev, copy.demoLogRecover[1]]);
    }, copy.demoGuards.length * 240 + 120);

    schedule(() => {
      setLogs((prev) => [...prev, copy.demoLogRecover[2]]);
    }, copy.demoGuards.length * 240 + 520);

    schedule(() => {
      setState("recovered");
      setLoopCount(0);
      setLogs((prev) => [...prev, copy.demoLogRecover[3], copy.demoLogRecover[4]]);
    }, copy.demoGuards.length * 240 + 980);
  };

  const handleReset = () => {
    clearTimers();
    setState("idle");
    setCheckedIdx(-1);
    setLoopCount(0);
    setLogs([copy.demoLogInit]);
  };

  const badgeText =
    state === "idle"
      ? copy.demoBadgeIdle
      : state === "hung"
        ? copy.demoBadgeHung
        : state === "checking"
          ? copy.demoBadgeChecking
          : state === "safe"
            ? copy.demoBadgeSafe
            : copy.demoBadgeRecovered;

  const progressPct = state === "idle" ? 0 : state === "recovered" ? 100 : 99;

  return (
    <div className={`hud-card demo-console state-${state}`}>
      <div className="demo-header">
        <div className="demo-title-row">
          <Terminal size={18} className="icon-accent" />
          <span className="demo-title">{copy.demoTitle}</span>
        </div>
        <span className={`status-pill pill-${state}`}>{badgeText}</span>
      </div>

      <div className="demo-progress-wrap">
        <div className="demo-progress-meta">
          <span>{copy.demoProgressLabel}</span>
          <span className="mono">
            {progressPct}%
            {state === "hung" ? ` · LOOP ×${loopCount.toLocaleString()}` : ""}
          </span>
        </div>
        <div className="demo-progress-track">
          <div
            className="demo-progress-fill"
            style={{ width: `${progressPct}%` }}
          />
        </div>
      </div>

      <div className="demo-grid">
        <div className="demo-guards">
          <div className="demo-subhead">
            <ShieldCheck size={14} />
            <span>{copy.demoGuardTitle}</span>
          </div>
          {copy.demoGuards.map((guard, idx) => {
            const passed =
              state === "safe" ||
              state === "recovered" ||
              (state === "checking" && idx <= checkedIdx);
            const pendingCheck = state === "hung";
            return (
              <div
                key={guard.id}
                className={`guard-item ${passed ? "guard-pass" : pendingCheck ? "guard-wait" : ""}`}
              >
                <span className="guard-icon">
                  {passed ? (
                    <CheckCircle2 size={15} />
                  ) : pendingCheck ? (
                    <AlertTriangle size={15} />
                  ) : (
                    <ShieldCheck size={15} />
                  )}
                </span>
                <div className="guard-text">
                  <strong>{guard.label}</strong>
                  <span>{guard.detail}</span>
                </div>
                <span className="guard-tag mono">
                  {passed ? "PASS" : pendingCheck ? "WAIT" : "IDLE"}
                </span>
              </div>
            );
          })}
        </div>

        <div className="demo-terminal mono" role="log" aria-live="polite">
          {logs.map((line, i) => {
            const cls = line.includes("[ALERT]") || line.includes("missing")
              ? "log-err"
              : line.includes("[WARN]")
                ? "log-warn"
                : line.includes("[OK]") || line.includes("[SIGN]") || line.includes("PASSED")
                  ? "log-ok"
                  : "log-info";
            return (
              <div key={`${i}-${line.slice(0, 12)}`} className={`log-line ${cls}`}>
                {line}
              </div>
            );
          })}
        </div>
      </div>

      <div className="demo-actions">
        <button
          type="button"
          className="btn btn-primary btn-sm"
          onClick={handleSimulate}
          disabled={state === "checking" || state === "safe"}
        >
          <Play size={14} />
          <span>{copy.demoBtnSimulate}</span>
        </button>
        <button
          type="button"
          className="btn btn-ghost btn-sm"
          onClick={handleRestart}
          disabled={state !== "hung"}
        >
          <ShieldCheck size={14} />
          <span>{copy.demoBtnRestart}</span>
        </button>
        <button
          type="button"
          className="btn btn-text btn-sm"
          onClick={handleReset}
          disabled={state === "idle"}
        >
          <RotateCcw size={14} />
          <span>{copy.demoBtnReset}</span>
        </button>
      </div>
      <p className="demo-disclaimer">{copy.demoDisclaimer}</p>
    </div>
  );
}
