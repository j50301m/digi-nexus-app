import type { ImgHTMLAttributes } from "react";
import { useImageRecovery } from "../hooks/useImageRecovery";

export default function ApiImage({ src, onError, ...props }: ImgHTMLAttributes<HTMLImageElement>) {
  const image = useImageRecovery(src);
  return <img {...props} src={src} key={image.attempt} onError={event => {
    image.onError();
    onError?.(event);
  }} />;
}
