import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from "react";
import { getRecoveryVersion, probeNow, subscribe } from "../lib/maintenance";

export function useImageRecovery(path: string | null | undefined) {
  const recovery = useSyncExternalStore(subscribe, getRecoveryVersion, getRecoveryVersion);
  const [failure, setFailure] = useState<{ path: string; recovery: number } | null>(null);
  const [attempt, setAttempt] = useState(0);
  const requestEpoch = useRef(recovery);
  // Stamp the image request, not unrelated recovery renders.
  useLayoutEffect(() => { requestEpoch.current = recovery; }, [path, attempt]);
  useEffect(() => {
    if (failure && failure.path === path && failure.recovery !== recovery) {
      setFailure(null);
      setAttempt(value => value + 1);
    }
  }, [failure, path, recovery]);
  return {
    failed: failure !== null && failure.path === path,
    attempt,
    onError: () => {
      if (!path) return;
      setFailure({ path, recovery: requestEpoch.current });
      void probeNow();
    },
  };
}
