import { useCallback, useEffect, useState } from "react";
import * as ipc from "@/services/ipc";
import type {
  EnvironmentStatus,
  QuitDecision,
  QuitIncompleteEvent,
  QuitProgressEvent,
  QuitRequestedEvent,
} from "@/types/ipc";

const DEFAULT_STATUS: EnvironmentStatus = {
  platform: "macos",
  wslInstalled: null,
  distributions: [],
  selectedDistribution: null,
  savedDistributionMissing: false,
  diagnostics: [],
  ready: true,
};

export function useEnvironment() {
  const [status, setStatus] = useState<EnvironmentStatus>(DEFAULT_STATUS);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [quitRequest, setQuitRequest] = useState<QuitRequestedEvent | null>(null);
  const [quitProgress, setQuitProgress] = useState<QuitProgressEvent | null>(null);
  const [quitIncomplete, setQuitIncomplete] = useState<QuitIncompleteEvent | null>(null);

  const refresh = useCallback(async () => {
    try {
      const next = await ipc.getEnvironmentStatus();
      setStatus(next);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
    let active = true;
    const unlisteners: Array<() => void> = [];

    void ipc
      .onEnvironmentChanged((next) => {
        if (active) setStatus(next);
      })
      .then((fn) => unlisteners.push(fn));

    void ipc
      .onQuitRequested((payload) => {
        if (active) {
          setQuitIncomplete(null);
          setQuitProgress(null);
          setQuitRequest(payload);
        }
      })
      .then((fn) => unlisteners.push(fn));

    void ipc
      .onQuitProgress((payload) => {
        if (active) setQuitProgress(payload);
      })
      .then((fn) => unlisteners.push(fn));

    void ipc
      .onQuitIncomplete((payload) => {
        if (active) setQuitIncomplete(payload);
      })
      .then((fn) => unlisteners.push(fn));

    return () => {
      active = false;
      for (const unlisten of unlisteners) {
        unlisten();
      }
    };
  }, [refresh]);

  const select = useCallback(async (name: string) => {
    setLoading(true);
    setError(null);
    try {
      const next = await ipc.selectWslDistro(name);
      setStatus(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  const startDistro = useCallback(async (name: string) => {
    setLoading(true);
    setError(null);
    try {
      const next = await ipc.startWslDistro(name);
      setStatus(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  const resolveQuit = useCallback(async (decision: QuitDecision) => {
    await ipc.resolveQuit(decision);
    if (decision.action === "keep") {
      setQuitRequest(null);
    }
  }, []);

  const cancelQuit = useCallback(async () => {
    await ipc.cancelQuit();
    setQuitRequest(null);
    setQuitProgress(null);
    setQuitIncomplete(null);
  }, []);

  return {
    status,
    loading,
    error,
    refresh,
    select,
    startDistro,
    quitRequest,
    quitProgress,
    quitIncomplete,
    resolveQuit,
    cancelQuit,
  };
}
