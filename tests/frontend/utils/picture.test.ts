import { describe, expect, it, vi } from 'vitest';

import { pictureUrl } from '@/utils/picture';

vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path: string, protocol: string) => `${protocol}://localhost/${path}`,
}));

describe('pictureUrl', () => {
  it('addresses a saved picture through the app, never the internet', () => {
    expect(pictureUrl('0123456789abcdef.jpg')).toBe('picture://localhost/0123456789abcdef.jpg');
    expect(pictureUrl('')).toBe('');
  });
});
