import { useCallback, useEffect, useRef, useState } from "react";

export interface AudioInputDevice {
  deviceId: string;
  label: string;
}

interface UseMicLipSyncOptions {
  threshold: number;
  sensitivity: number;
  onMouthChange: (mouthOpen: number) => void;
}

export function useMicLipSync({
  threshold,
  sensitivity,
  onMouthChange,
}: UseMicLipSyncOptions) {
  const [devices, setDevices] = useState<AudioInputDevice[]>([]);
  const [selectedDeviceId, setSelectedDeviceId] = useState<string>("");
  const [isRunning, setIsRunning] = useState(false);
  const [volume, setVolume] = useState(0);
  const [error, setError] = useState<string | null>(null);

  const streamRef = useRef<MediaStream | null>(null);
  const audioCtxRef = useRef<AudioContext | null>(null);
  const rafRef = useRef<number | null>(null);
  const smoothedMouthRef = useRef<number>(0);
  const lastSentMouthRef = useRef<number>(-1);
  const lastSentAtRef = useRef<number>(0);

  const thresholdRef = useRef(threshold);
  const sensitivityRef = useRef(sensitivity);
  const onMouthChangeRef = useRef(onMouthChange);

  useEffect(() => {
    thresholdRef.current = threshold;
  }, [threshold]);

  useEffect(() => {
    sensitivityRef.current = sensitivity;
  }, [sensitivity]);

  useEffect(() => {
    onMouthChangeRef.current = onMouthChange;
  }, [onMouthChange]);

  const refreshDevices = useCallback(async () => {
    if (!navigator.mediaDevices?.enumerateDevices) {
      return;
    }
    try {
      const list = await navigator.mediaDevices.enumerateDevices();
      const inputs = list
        .filter((d) => d.kind === "audioinput")
        .map((d, index) => ({
          deviceId: d.deviceId,
          label: d.label || `マイク ${index + 1}`,
        }));
      setDevices(inputs);
      setSelectedDeviceId((prev) => {
        if (prev && inputs.some((d) => d.deviceId === prev)) {
          return prev;
        }
        return inputs[0]?.deviceId ?? "";
      });
    } catch (err) {
      setError(`マイク一覧の取得に失敗しました: ${String(err)}`);
    }
  }, []);

  const stop = useCallback(() => {
    if (rafRef.current !== null) {
      cancelAnimationFrame(rafRef.current);
      rafRef.current = null;
    }
    if (streamRef.current) {
      streamRef.current.getTracks().forEach((track) => track.stop());
      streamRef.current = null;
    }
    if (audioCtxRef.current) {
      void audioCtxRef.current.close();
      audioCtxRef.current = null;
    }
    smoothedMouthRef.current = 0;
    lastSentMouthRef.current = -1;
    setIsRunning(false);
    setVolume(0);
    onMouthChangeRef.current(0);
  }, []);

  const start = useCallback(
    async (deviceIdOverride?: string) => {
      stop();
      setError(null);

      if (!navigator.mediaDevices?.getUserMedia) {
        setError("この環境ではマイク入力（getUserMedia）が利用できません。");
        return;
      }

      const targetDeviceId = deviceIdOverride ?? selectedDeviceId;

      try {
        const audioConstraint: MediaTrackConstraints | boolean = targetDeviceId
          ? {
              deviceId: { exact: targetDeviceId },
              echoCancellation: false,
              noiseSuppression: false,
              autoGainControl: false,
            }
          : {
              echoCancellation: false,
              noiseSuppression: false,
              autoGainControl: false,
            };

        const stream = await navigator.mediaDevices.getUserMedia({
          audio: audioConstraint,
          video: false,
        });

        const audioCtx = new AudioContext();
        const source = audioCtx.createMediaStreamSource(stream);
        const analyser = audioCtx.createAnalyser();
        analyser.fftSize = 1024;
        analyser.smoothingTimeConstant = 0.25;
        source.connect(analyser);

        streamRef.current = stream;
        audioCtxRef.current = audioCtx;
        setIsRunning(true);

        // Refresh labels now that permission has been granted.
        void refreshDevices();

        const buffer = new Float32Array(analyser.fftSize);

        const tick = (now: number) => {
          analyser.getFloatTimeDomainData(buffer);
          let sumSquares = 0;
          for (let i = 0; i < buffer.length; i += 1) {
            const sample = buffer[i];
            sumSquares += sample * sample;
          }
          const rms = Math.sqrt(sumSquares / buffer.length);
          const normalizedVolume = Math.min(1, rms * 4.5);
          setVolume(normalizedVolume);

          const gate = thresholdRef.current;
          const gain = sensitivityRef.current;

          let targetMouth = 0;
          if (normalizedVolume > gate) {
            const above = (normalizedVolume - gate) / Math.max(0.05, 1 - gate);
            targetMouth = Math.min(1, above * gain);
          }

          // Smooth attack & release so lip-sync feels natural.
          const current = smoothedMouthRef.current;
          const factor = targetMouth > current ? 0.5 : 0.22;
          let next = current + (targetMouth - current) * factor;
          if (next < 0.01) {
            next = 0;
          }
          smoothedMouthRef.current = next;

          const elapsed = now - lastSentAtRef.current;
          const delta = Math.abs(next - lastSentMouthRef.current);
          if (elapsed >= 33 && (delta >= 0.01 || (next === 0 && lastSentMouthRef.current !== 0))) {
            lastSentMouthRef.current = next;
            lastSentAtRef.current = now;
            onMouthChangeRef.current(next);
          }

          rafRef.current = requestAnimationFrame(tick);
        };

        rafRef.current = requestAnimationFrame(tick);
      } catch (err) {
        setError(`マイクの起動に失敗しました: ${err instanceof Error ? err.message : String(err)}`);
        stop();
      }
    },
    [refreshDevices, selectedDeviceId, stop],
  );

  useEffect(() => {
    void refreshDevices();
    return () => {
      stop();
    };
  }, [refreshDevices, stop]);

  return {
    devices,
    selectedDeviceId,
    setSelectedDeviceId,
    isRunning,
    volume,
    error,
    start,
    stop,
    refreshDevices,
  };
}
