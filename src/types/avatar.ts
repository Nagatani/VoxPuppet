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
  base: PartOffset;
  eyes: PartOffset;
  mouth: PartOffset;
}

export interface ExpressionOption {
  id: string;
  label: string;
  shortcut?: string | null;
}

export interface LayeredParts {
  base?: string;
  eyesOpen?: string;
  eyesBlink?: string;
  mouthClosed?: string;
  mouthHalf?: string;
  mouthOpen?: string;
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

export const BUILTIN_AVATAR_ID = "builtin-svg";

export const DEFAULT_EXPRESSIONS: ExpressionOption[] = [
  { id: "neutral", label: "通常", shortcut: "Ctrl+Shift+1" },
  { id: "happy", label: "笑顔", shortcut: "Ctrl+Shift+2" },
  { id: "surprised", label: "驚き", shortcut: "Ctrl+Shift+3" },
  { id: "angry", label: "怒り", shortcut: "Ctrl+Shift+4" },
];
