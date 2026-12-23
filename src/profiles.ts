export interface Profile {
  textMin: number;
  textScale: number[];
  controlMin: number;
  controlDefault: number;
}

export const PROFILES = {
  touch: { textMin: 11, textScale: [11, 12, 13, 15, 16, 17, 20, 22, 28, 34], controlMin: 28, controlDefault: 44 },
  desktop: { textMin: 10, textScale: [10, 11, 12, 13, 15, 17, 22, 26], controlMin: 20, controlDefault: 28 },
} satisfies Record<string, Profile>;

export type ProfileName = keyof typeof PROFILES;
