import { useEffect, useState } from "react";

interface DummyAvatarProps {
  mouthOpen: number;
  expression: string;
  lookX?: number;
  lookY?: number;
  className?: string;
}

export function DummyAvatar({
  mouthOpen,
  expression,
  lookX = 0,
  lookY = 0,
  className,
}: DummyAvatarProps) {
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

  const clamped = Math.max(0, Math.min(1, mouthOpen));
  const talkBounce = clamped * -5;
  const lx = lookX;
  const ly = lookY;
  const tr = (x: number, y: number) => `translate(${x.toFixed(2)}, ${y.toFixed(2)})`;

  const browPaths = (() => {
    switch (expression) {
      case "happy":
        return {
          left: "M100 132 Q118 122 134 132",
          right: "M186 132 Q202 122 220 132",
        };
      case "surprised":
        return {
          left: "M100 124 Q118 112 134 124",
          right: "M186 124 Q202 112 220 124",
        };
      case "angry":
        return {
          left: "M98 130 L136 144",
          right: "M222 130 L184 144",
        };
      default:
        return {
          left: "M100 138 Q118 130 134 138",
          right: "M186 138 Q202 130 220 138",
        };
    }
  })();

  const blushOpacity =
    expression === "happy" ? 0.75 : expression === "angry" ? 0.25 : expression === "surprised" ? 0.35 : 0.45;

  const renderMouth = () => {
    if (clamped < 0.05) {
      if (expression === "happy") {
        return (
          <path
            d="M -22 -2 Q 0 14 22 -2"
            fill="none"
            stroke="#2d3142"
            strokeWidth={5}
            strokeLinecap="round"
          />
        );
      }
      if (expression === "surprised") {
        return (
          <circle cx={0} cy={4} r={8} fill="#6d213c" stroke="#2d3142" strokeWidth={5} />
        );
      }
      if (expression === "angry") {
        return (
          <path
            d="M -18 6 Q 0 -4 18 6"
            fill="none"
            stroke="#2d3142"
            strokeWidth={5}
            strokeLinecap="round"
          />
        );
      }
      return (
        <path
          d="M -20 0 Q 0 6 20 0"
          fill="none"
          stroke="#2d3142"
          strokeWidth={5}
          strokeLinecap="round"
        />
      );
    }

    const width = expression === "surprised" ? 14 + clamped * 12 : 18 + clamped * 12;
    const height = 4 + clamped * 28;
    const topCurve = expression === "angry" ? -4 : expression === "happy" ? -2 : 0;
    const pathD = `M ${-width} 0 Q 0 ${topCurve} ${width} 0 Q ${width * 0.85} ${height} 0 ${height} Q ${-width * 0.85} ${height} ${-width} 0 Z`;

    return (
      <>
        <path
          d={pathD}
          fill="#6d213c"
          stroke="#2d3142"
          strokeWidth={5}
          strokeLinecap="round"
          strokeLinejoin="round"
        />
        {clamped > 0.25 && (
          <ellipse
            cx={0}
            cy={height * 0.72}
            rx={width * 0.52}
            ry={Math.max(3, height * 0.25)}
            fill="#ff758f"
          />
        )}
      </>
    );
  };

  const renderEyes = () => {
    const pupilTransform = tr(lx * 6, ly * 4);

    if (expression === "happy") {
      return (
        <g stroke="#2d3142" strokeWidth={6} strokeLinecap="round" fill="none">
          <path d="M102 172 Q118 150 134 172" />
          <path d="M186 172 Q202 150 218 172" />
        </g>
      );
    }

    if (isBlinking) {
      return (
        <g stroke="#2d3142" strokeWidth={5} strokeLinecap="round" fill="none">
          <path d="M104 168 Q118 176 132 168" />
          <path d="M188 168 Q202 176 216 168" />
        </g>
      );
    }

    if (expression === "surprised") {
      return (
        <g>
          <circle cx={118} cy={166} r={18} fill="#ffffff" stroke="#2d3142" strokeWidth={5} />
          <circle cx={202} cy={166} r={18} fill="#ffffff" stroke="#2d3142" strokeWidth={5} />
          <g transform={pupilTransform}>
            <circle cx={118} cy={166} r={8} fill="#2d3142" />
            <circle cx={114} cy={161} r={3} fill="#ffffff" />
            <circle cx={202} cy={166} r={8} fill="#2d3142" />
            <circle cx={198} cy={161} r={3} fill="#ffffff" />
          </g>
        </g>
      );
    }

    if (expression === "angry") {
      return (
        <g>
          <ellipse cx={118} cy={168} rx={16} ry={15} fill="#ffffff" stroke="#2d3142" strokeWidth={4} />
          <ellipse cx={202} cy={168} rx={16} ry={15} fill="#ffffff" stroke="#2d3142" strokeWidth={4} />
          <g transform={pupilTransform}>
            <circle cx={118} cy={168} r={9} fill="#2d3142" />
            <circle cx={115} cy={164} r={3} fill="#ffffff" />
            <circle cx={202} cy={168} r={9} fill="#2d3142" />
            <circle cx={199} cy={164} r={3} fill="#ffffff" />
          </g>
        </g>
      );
    }

    return (
      <g>
        <ellipse cx={118} cy={166} rx={17} ry={19} fill="#ffffff" stroke="#2d3142" strokeWidth={3.5} />
        <ellipse cx={202} cy={166} rx={17} ry={19} fill="#ffffff" stroke="#2d3142" strokeWidth={3.5} />
        <g transform={pupilTransform}>
          <ellipse cx={118} cy={166} rx={10} ry={12} fill="#2d3142" />
          <circle cx={114} cy={161} r={4} fill="#ffffff" />
          <circle cx={121} cy={170} r={2} fill="#ffffff" opacity={0.85} />
          <ellipse cx={202} cy={166} rx={10} ry={12} fill="#2d3142" />
          <circle cx={198} cy={161} r={4} fill="#ffffff" />
          <circle cx={205} cy={170} r={2} fill="#ffffff" opacity={0.85} />
        </g>
      </g>
    );
  };

  const rotY = (lx * 6).toFixed(2);
  const rotX = (-ly * 4.5).toFixed(2);

  return (
    <svg
      viewBox="0 0 320 320"
      className={className}
      style={{
        transform: `perspective(800px) translateY(${talkBounce.toFixed(2)}px) rotateY(${rotY}deg) rotateX(${rotX}deg)`,
      }}
      role="img"
      aria-label="VoxPuppet Avatar Preview"
    >
      <g>
        <g transform={tr(-lx * 4, -ly * 2)}>
          <ellipse cx={160} cy={176} rx={112} ry={116} fill="#2d3142" />
          <path d="M56 170 Q44 260 88 286 L232 286 Q276 260 264 170 Z" fill="#252838" />
        </g>

        <g transform={tr(lx * 3, ly * 2)}>
          <circle cx={62} cy={174} r={18} fill="#ffe0cc" stroke="#2d3142" strokeWidth={4} />
          <circle cx={258} cy={174} r={18} fill="#ffe0cc" stroke="#2d3142" strokeWidth={4} />
          <ellipse cx={160} cy={170} rx={98} ry={102} fill="#ffe6d5" stroke="#2d3142" strokeWidth={5} />
          <ellipse cx={104} cy={194} rx={16} ry={9} fill="#ff8fa3" opacity={blushOpacity} />
          <ellipse cx={216} cy={194} rx={16} ry={9} fill="#ff8fa3" opacity={blushOpacity} />
        </g>

        <g transform={tr(lx * 5.5, ly * 3.5)} stroke="#2d3142" strokeWidth={5} strokeLinecap="round" fill="none">
          <path d={browPaths.left} />
          <path d={browPaths.right} />
        </g>

        <g transform={tr(lx * 5, ly * 3)}>{renderEyes()}</g>

        <g transform={tr(lx * 4.5, ly * 3)}>
          <g transform="translate(160, 214)">{renderMouth()}</g>
        </g>

        <g transform={tr(lx * 5.5, ly * 3)}>
          <path
            d="M64 148 Q74 66 160 64 Q246 66 256 148 Q228 118 202 132 Q186 98 160 124 Q134 98 118 132 Q92 118 64 148 Z"
            fill="#3a3f5c"
            stroke="#2d3142"
            strokeWidth={4}
            strokeLinejoin="round"
          />
        </g>
      </g>
    </svg>
  );
}
