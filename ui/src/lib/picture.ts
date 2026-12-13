// Préparation d'une image de fond de plan avant de la confier au cœur (docs/adr/0018-fond-de-plan.md) : réduite à
// 2 500 px sur son grand côté et réencodée en JPEG. Elle reste lisible pour décalquer, pèse quelques centaines de
// ko, et perd au passage ce qu'une photo transporte (position GPS, appareil). Le cœur la vérifie de nouveau.

import { FileError } from './bridge';

const MAX_SIDE = 2500;
// Avant réduction : au-delà, ce n'est plus une photo ou un scan ordinaire.
const MAX_SOURCE_BYTES = 40 * 1024 * 1024;
// Pixels de l'image d'origine, lus dans son en-tête avant de la décoder : un fichier de quelques Mo peut annoncer
// 30 000 × 30 000 px, soit plusieurs Go une fois décodé, de quoi faire tomber la page.
const MAX_SOURCE_PIXELS = 50_000_000;

/** Largeur et hauteur annoncées par l'en-tête d'un PNG ou d'un JPEG ; `null` si elles n'y sont pas trouvées. */
function declaredSize(b: Uint8Array): [number, number] | null {
  const be16 = (i: number) => (b[i] << 8) | b[i + 1];
  const be32 = (i: number) => ((b[i] << 24) >>> 0) + (b[i + 1] << 16) + (b[i + 2] << 8) + b[i + 3];
  if (b.length >= 24 && b[0] === 0x89 && b[1] === 0x50 && b[2] === 0x4e && b[3] === 0x47) return [be32(16), be32(20)];
  if (b.length < 4 || b[0] !== 0xff || b[1] !== 0xd8) return null;
  let i = 2;
  while (i + 4 <= b.length) {
    if (b[i] !== 0xff) return null;
    const m = b[i + 1];
    if (m === 0xff) { i += 1; continue; }
    if ((m >= 0xd0 && m <= 0xd9) || m === 0x01) { i += 2; continue; }
    const len = be16(i + 2);
    if (len < 2) return null;
    if (m >= 0xc0 && m <= 0xcf && m !== 0xc4 && m !== 0xc8 && m !== 0xcc) return i + 9 <= b.length ? [be16(i + 7), be16(i + 5)] : null;
    i += 2 + len;
  }
  return null;
}

/** L'image choisie, réduite, en base64 (sans l'en-tête `data:`). */
export async function shrink(file: File, maxSide = MAX_SIDE): Promise<string> {
  if (file.type !== 'image/jpeg' && file.type !== 'image/png') throw new FileError('picture_not_supported');
  if (file.size > MAX_SOURCE_BYTES) throw new FileError('picture_too_large');
  // L'en-tête se lit dans le premier demi-mégaoctet (les données EXIF d'une photo le précèdent parfois).
  const size = declaredSize(new Uint8Array(await file.slice(0, 512 * 1024).arrayBuffer()));
  if (!size) throw new FileError('picture_not_supported');
  if (size[0] * size[1] > MAX_SOURCE_PIXELS) throw new FileError('picture_too_large');
  let bitmap: ImageBitmap;
  try {
    // Tournée comme l'indique la photo (téléphone tenu en hauteur).
    bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' });
  } catch {
    throw new FileError('picture_not_supported');
  }
  const k = Math.min(1, maxSide / Math.max(bitmap.width, bitmap.height));
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round(bitmap.width * k));
  canvas.height = Math.max(1, Math.round(bitmap.height * k));
  const ctx = canvas.getContext('2d');
  if (!ctx) throw new FileError('picture_not_supported');
  // Un PNG transparent devient blanc : le JPEG n'a pas de transparence.
  ctx.fillStyle = '#fff';
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  bitmap.close();
  const url = canvas.toDataURL('image/jpeg', 0.85);
  return url.slice(url.indexOf(',') + 1);
}
