import { useEffect, useState } from "react";
import { DummyAvatar } from "./DummyAvatar";
import {
  DEFAULT_TRACKING_CONFIG,
  type AvatarManifest,
  type PartOffset,
} from "../types/avatar";

interface AvatarRendererProps {
  manifest: AvatarManifest | null;
  serverBaseUrl: string;
  revision: number;
  mouthOpen: number;
  expression: string;
  lookX: number;
  lookY: number;
  trackingEnabled: boolean;
  trackingIntensity: number;
  className?: string;
}

function buildUrl(baseUrl: string, path: string | undefined, revision: number): string | null {
  if (!path) return null;
  return `${baseUrl}${path}?v=${revision}`;
}

function translateStyle(x: number, y: number): React.CSSProperties {
  return { transform: `translate(${x.toFixed(2)}px, ${y.toFixed(2)}px)` };
}

function offsetVal(offset: PartOffset | undefined): { x: number; y: number } {
  return { x: offset?.x ?? 0, y: offset?.y ?? 0 };
}

export function AvatarRenderer({
  manifest,
  serverBaseUrl,
  revision,
  mouthOpen,
  expression,
  lookX,
  lookY,
  trackingEnabled,
  trackingIntensity,
  className,
}: AvatarRendererProps) {
  const [isBlinking, setIsBlinking] = useState(false);

  useEffect(() => {
    let blinkTimer: number;
    let reopenTimer: number;

    const scheduleBlink = () => {
      const delay = 2400 + Math.random() * 3200;
      blinkTimer = window.setTimeout(() => {
        setIsBlinking(true);
        reopenTimer = window.setTimeout(() => {
          setIsBlinking(false);
          scheduleBlink();
        }, 130);
      }, delay);
    };

    scheduleBlink();
    return () => {
      window.clearTimeout(blinkTimer);
      window.clearTimeout(reopenTimer);
    };
  }, []);

  const lx = trackingEnabled ? lookX * trackingIntensity : 0;
  const ly = trackingEnabled ? lookY * trackingIntensity : 0;

  if (!manifest || manifest.mode === "builtin") {
    return (
      <DummyAvatar
        mouthOpen={mouthOpen}
        expression={expression}
        lookX={lx}
        lookY={ly}
        className={className}
      />
    );
  }

  const clamped = Math.max(0, Math.min(1, mouthOpen));
  const talkBounce = clamped * -(manifest.animation?.talkBounce ?? 5);
  const tr = manifest.tracking ?? DEFAULT_TRACKING_CONFIG;
  const tiltDeg = tr.tiltDeg ?? 6.0;
  const rotY = (lx * tiltDeg).toFixed(2);
  const rotX = (-ly * tiltDeg * 0.75).toFixed(2);

  const containerStyle: React.CSSProperties = {
    transform: `perspective(800px) translateY(${talkBounce.toFixed(2)}px) rotateY(${rotY}deg) rotateX(${rotX}deg)`,
  };

  if (manifest.mode === "layered") {
    const baseParts = manifest.layered ?? {};
    const exprParts = manifest.layeredExpressions?.[expression] ?? {};
    const pick = <K extends keyof typeof baseParts>(key: K) =>
      buildUrl(serverBaseUrl, exprParts[key] ?? baseParts[key], revision);

    const backHairUrl = pick("backHair");
    const baseUrl = pick("base");
    const eyesOpenUrl = pick("eyesOpen");
    const eyesBlinkUrl = pick("eyesBlink");
    const pupilsUrl = pick("pupils");
    const eyeMaskUrl = pick("eyeMask");
    const mouthClosedUrl = pick("mouthClosed");
    const mouthHalfUrl = pick("mouthHalf");
    const mouthOpenUrl = pick("mouthOpen");
    const frontHairUrl = pick("frontHair");

    const eyesUrl =
      isBlinking && (!exprParts.base || exprParts.eyesBlink)
        ? eyesBlinkUrl ?? eyesOpenUrl
        : eyesOpenUrl;
    let mouthUrl = mouthClosedUrl;
    if (clamped >= 0.45) {
      mouthUrl = mouthOpenUrl ?? mouthHalfUrl ?? mouthClosedUrl;
    } else if (clamped >= 0.08) {
      mouthUrl = mouthHalfUrl ?? mouthOpenUrl ?? mouthClosedUrl;
    }

    const backOff = offsetVal(manifest.offsets?.backHair);
    const baseOff = offsetVal(manifest.offsets?.base);
    const eyesOff = offsetVal(manifest.offsets?.eyes);
    const pupilsOff = offsetVal(manifest.offsets?.pupils);
    const mouthOff = offsetVal(manifest.offsets?.mouth);
    const frontOff = offsetVal(manifest.offsets?.frontHair);

    const backX = backOff.x + lx * (tr.backHair?.x ?? -4);
    const backY = backOff.y + ly * (tr.backHair?.y ?? -2);
    const baseX = baseOff.x + lx * (tr.base?.x ?? 4);
    const baseY = baseOff.y + ly * (tr.base?.y ?? 2.5);
    const eyesX = eyesOff.x + lx * (tr.eyes?.x ?? 7);
    const eyesY = eyesOff.y + ly * (tr.eyes?.y ?? 4.5);
    const pupilsX = pupilsOff.x + lx * (tr.pupils?.x ?? 13);
    const pupilsY = pupilsOff.y + ly * (tr.pupils?.y ?? 8);
    const mouthX = mouthOff.x + lx * (tr.mouth?.x ?? 6);
    const mouthY = mouthOff.y + ly * (tr.mouth?.y ?? 4);
    const frontX = frontOff.x + lx * (tr.frontHair?.x ?? 6.5);
    const frontY = frontOff.y + ly * (tr.frontHair?.y ?? 3.5);

    const exprReplacesFullBase = Boolean(exprParts.base && !exprParts.pupils);
    const showPupils = Boolean(
      pupilsUrl && !isBlinking && !exprReplacesFullBase && expression !== "happy",
    );
    const maskWrapStyle: React.CSSProperties = {
      ...translateStyle(eyesX, eyesY),
      ...(eyeMaskUrl
        ? {
            maskImage: `url("${eyeMaskUrl}")`,
            WebkitMaskImage: `url("${eyeMaskUrl}")`,
          }
        : {}),
    };

    return (
      <div className={`avatar-image-stack ${className ?? ""}`} style={containerStyle}>
        {backHairUrl && (
          <img
            src={backHairUrl}
            alt=""
            className="avatar-layer"
            style={translateStyle(backX, backY)}
            draggable={false}
          />
        )}
        {baseUrl && (
          <img
            src={baseUrl}
            alt=""
            className="avatar-layer"
            style={translateStyle(baseX, baseY)}
            draggable={false}
          />
        )}
        {eyesUrl && (
          <img
            src={eyesUrl}
            alt=""
            className="avatar-layer"
            style={translateStyle(eyesX, eyesY)}
            draggable={false}
          />
        )}
        {showPupils && pupilsUrl && (
          <div className="avatar-mask-wrap" style={maskWrapStyle}>
            <img
              src={pupilsUrl}
              alt=""
              className="avatar-layer"
              style={translateStyle(pupilsX - eyesX, pupilsY - eyesY)}
              draggable={false}
            />
          </div>
        )}
        {mouthUrl && (
          <img
            src={mouthUrl}
            alt=""
            className="avatar-layer"
            style={translateStyle(mouthX, mouthY)}
            draggable={false}
          />
        )}
        {frontHairUrl && (
          <img
            src={frontHairUrl}
            alt=""
            className="avatar-layer"
            style={translateStyle(frontX, frontY)}
            draggable={false}
          />
        )}
      </div>
    );
  }

  // Sprite (PNGTuber single-image swap) mode
  const baseSprite = manifest.sprite ?? {};
  const exprSprite = manifest.spriteExpressions?.[expression] ?? {};
  const idleUrl = buildUrl(serverBaseUrl, exprSprite.idle ?? baseSprite.idle, revision);
  const talkUrl = buildUrl(serverBaseUrl, exprSprite.talk ?? baseSprite.talk, revision);
  const idleBlinkUrl = buildUrl(
    serverBaseUrl,
    exprSprite.idleBlink ?? baseSprite.idleBlink,
    revision,
  );
  const talkBlinkUrl = buildUrl(
    serverBaseUrl,
    exprSprite.talkBlink ?? baseSprite.talkBlink,
    revision,
  );

  const talking = clamped >= 0.08;
  const activeSpriteUrl = talking
    ? isBlinking
      ? talkBlinkUrl ?? talkUrl ?? idleBlinkUrl ?? idleUrl
      : talkUrl ?? idleUrl
    : isBlinking
      ? idleBlinkUrl ?? idleUrl
      : idleUrl;

  const baseOff = offsetVal(manifest.offsets?.base);
  const sx = baseOff.x + lx * (tr.base?.x ?? 4);
  const sy = baseOff.y + ly * (tr.base?.y ?? 2.5);

  return (
    <div className={`avatar-image-stack ${className ?? ""}`} style={containerStyle}>
      {activeSpriteUrl && (
        <img
          src={activeSpriteUrl}
          alt={manifest.name}
          className="avatar-layer"
          style={translateStyle(sx, sy)}
          draggable={false}
        />
      )}
    </div>
  );
}
