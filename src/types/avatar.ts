export type ExpressionId = "neutral" | "happy" | "surprised" | "angry";

export interface AvatarState {
  mouthOpen: number;
  expression: ExpressionId;
  updatedAt: number;
}

export interface ServerInfo {
  port: number;
  overlayUrl: string;
  wsUrl: string;
}

export interface OverlayStatus {
  open: boolean;
  clickThrough: boolean;
}

export interface ExpressionMeta {
  id: ExpressionId;
  label: string;
  shortcut: string;
}

export const EXPRESSIONS: ExpressionMeta[] = [
  { id: "neutral", label: "通常", shortcut: "Ctrl+Shift+1" },
  { id: "happy", label: "笑顔", shortcut: "Ctrl+Shift+2" },
  { id: "surprised", label: "驚き", shortcut: "Ctrl+Shift+3" },
  { id: "angry", label: "怒り", shortcut: "Ctrl+Shift+4" },
];
