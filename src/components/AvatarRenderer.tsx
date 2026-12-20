import { useEffect, useState } from "react";
import { DummyAvatar } from "./DummyAvatar";
import type { AvatarManifest, PartOffset } from "../types/avatar";

interface AvatarRendererProps {
  manifest: AvatarManifest | null;
  serverBaseUrl: string;
  revision: number;
  mouthOpen: number;
  expression: string;
  className?: string;
}

function buildUrl(baseUrl: string, path: string | undefined, revision: number): string | null {
  if (!path) return null;
  return `${baseUrl}${path}?v=${revision}`;
}

function offsetStyle(offset?: PartOffset): React.CSSProperties | undefined {
  if (!offset || (!offset.x && !offset.y)) return undefined;
  return { transform: `translate(${offset.x}px, ${offset.y}px)` };
}

export function AvatarRenderer({
  manifest,
  serverBaseUrl,
  revision,
  mouthOpen,
  expression,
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

  if (!manifest || manifest.mode === "builtin") {
    return (
      <DummyAvatar
        mouthOpen={mouthOpen}
        expression={expression}
        className={className}
      />
    );
  }

  const clamped = Math.max(0, Math.min(1, mouthOpen));
  const talkBounce = clamped * -(manifest.animation?.talkBounce ?? 5);
  const containerStyle: React.CSSProperties = {
    transform: `translateY(${talkBounce.toFixed(2)}px)`,
  };

  if (manifest.mode === "layered") {
    const baseParts = manifest.layered ?? {};
    const exprParts = manifest.layeredExpressions?.[expression] ?? {};

    const baseUrl = buildUrl(serverBaseUrl, exprParts.base ?? baseParts.base, revision);
    const eyesOpenUrl = buildUrl(
      serverBaseUrl,
      exprParts.eyesOpen ?? baseParts.eyesOpen,
      revision,
    );
    const eyesBlinkUrl = buildUrl(
      serverBaseUrl,
      exprParts.eyesBlink ?? baseParts.eyesBlink,
      revision,
    );
    const mouthClosedUrl = buildUrl(
      serverBaseUrl,
      exprParts.mouthClosed ?? baseParts.mouthClosed,
      revision,
    );
    const mouthHalfUrl = buildUrl(
      serverBaseUrl,
      exprParts.mouthHalf ?? baseParts.mouthHalf,
      revision,
    );
    const mouthOpenUrl = buildUrl(
      serverBaseUrl,
      exprParts.mouthOpen ?? baseParts.mouthOpen,
      revision,
    );

    const eyesUrl = isBlinking ? eyesBlinkUrl ?? eyesOpenUrl : eyesOpenUrl;
    let mouthUrl = mouthClosedUrl;
    if (clamped >= 0.45) {
      mouthUrl = mouthOpenUrl ?? mouthHalfUrl ?? mouthClosedUrl;
    } else if (clamped >= 0.08) {
      mouthUrl = mouthHalfUrl ?? mouthOpenUrl ?? mouthClosedUrl;
    }

    return (
      <div className={`avatar-image-stack ${className ?? ""}`} style={containerStyle}>
        {baseUrl && (
          <img
            src={baseUrl}
            alt=""
            className="avatar-layer"
            style={offsetStyle(manifest.offsets?.base)}
            draggable={false}
          />
        )}
        {eyesUrl && (
          <img
            src={eyesUrl}
            alt=""
            className="avatar-layer"
            style={offsetStyle(manifest.offsets?.eyes)}
            draggable={false}
          />
        )}
        {mouthUrl && (
          <img
            src={mouthUrl}
            alt=""
            className="avatar-layer"
            style={offsetStyle(manifest.offsets?.mouth)}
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

  return (
    <div className={`avatar-image-stack ${className ?? ""}`} style={containerStyle}>
      {activeSpriteUrl && (
        <img
          src={activeSpriteUrl}
          alt={manifest.name}
          className="avatar-layer"
          style={offsetStyle(manifest.offsets?.base)}
          draggable={false}
        />
      )}
    </div>
  );
}
