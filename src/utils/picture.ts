import { convertFileSrc } from '@tauri-apps/api/core';

/**
 * The address of a saved product picture, empty when there is none. The app
 * serves the files itself through its `picture` protocol.
 */
const pictureUrl = (name: string): string => (name === '' ? '' : convertFileSrc(name, 'picture'));

export { pictureUrl };
