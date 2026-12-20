export type AvatarMode = "builtin" | "layered" | "sprite";

export interface AvatarAnimationConfig {
  idleBob: boolean;
  idleBobAmplitude: number;
  talkBounce: number;
}

export interface PartOffset {
  x: number;
  y: number;
}

export interface AvatarOffsets {
  backHair?: PartOffset;
  base?: PartOffset;
  eyes?: PartOffset;
  pupils?: PartOffset;
  mouth?: PartOffset;
  frontHair?: PartOffset;
}

export interface ParallaxRange {
  x: number;
  y: number;
}

export interface AvatarTrackingConfig {
  tiltDeg: number;
  backHair: ParallaxRange;
  base: ParallaxRange;
  eyes: ParallaxRange;
  pupils: ParallaxRange;
  mouth: ParallaxRange;
  frontHair: ParallaxRange;
}

export interface ExpressionOption {
  id: string;
  label: string;
  shortcut?: string | null;
}

export interface LayeredParts {
  backHair?: string;
  base?: string;
  eyesOpen?: string;
  pupils?: string;
  eyeMask?: string;
  eyesBlink?: string;
  mouthClosed?: string;
  mouthHalf?: string;
  mouthOpen?: string;
  frontHair?: string;
}

export interface SpriteParts {
  idle?: string;
  talk?: string;
  idleBlink?: string;
  talkBlink?: string;
}

export interface AvatarManifest {
  id: string;
  name: string;
  mode: AvatarMode;
  animation: AvatarAnimationConfig;
  offsets: AvatarOffsets;
  tracking?: AvatarTrackingConfig;
  expressions: ExpressionOption[];
  layered?: LayeredParts;
  layeredExpressions?: Record<string, LayeredParts>;
  sprite?: SpriteParts;
  spriteExpressions?: Record<string, SpriteParts>;
}

export interface AvatarCatalog {
  avatarsDir: string;
  revision: number;
  avatars: AvatarManifest[];
}

export interface AvatarState {
  mouthOpen: number;
  expression: string;
  avatarId: string;
  avatarRevision: number;
  lookX: number;
  lookY: number;
  trackingEnabled: boolean;
  trackingIntensity: number;
  updatedAt: number;
}

export interface ServerInfo {
  port: number;
  baseUrl: string;
  overlayUrl: string;
  wsUrl: string;
}

export interface OverlayStatus {
  open: boolean;
  clickThrough: boolean;
}

export const DEFAULT_AVATAR_ID = "builtin-anime";
export const BUILTIN_AVATAR_ID = "builtin-svg";

export const DEFAULT_TRACKING_CONFIG: AvatarTrackingConfig = {
  tiltDeg: 2.0,
  backHair: { x: -4, y: -2 },
  base: { x: 4, y: 2.5 },
  eyes: { x: 7, y: 4.5 },
  pupils: { x: 13, y: 8 },
  mouth: { x: 6, y: 4 },
  frontHair: { x: 6.5, y: 3.5 },
};

export const DEFAULT_EXPRESSIONS: ExpressionOption[] = [
  { id: "neutral", label: "通常", shortcut: "Ctrl+Shift+1" },
  { id: "happy", label: "笑顔", shortcut: "Ctrl+Shift+2" },
  { id: "surprised", label: "驚き", shortcut: "Ctrl+Shift+3" },
  { id: "angry", label: "怒り", shortcut: "Ctrl+Shift+4" },
];
