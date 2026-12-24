import { type JSX } from "nsh";

export type ViewerFile = {
  id: string;
  name: string;
  directory?: boolean;
  children?: readonly ViewerFile[];
  size?: number;
  modified?: number;
  status?: string;
  description?: string;
  disabled?: boolean;
  thumbnail?: JSX.Element;
  caption?: string;
};
