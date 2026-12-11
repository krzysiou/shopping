import { useState } from 'react';

import { NoPhoto } from '@/components/product/NoPhoto';
import { pictureUrl } from '@/utils/picture';

/**
 * A product picture cut from a leaflet, or a drawing of a grocery bag when
 * there is none or it cannot be loaded.
 */
const ProductImage = ({ picture, size = 28 }: { picture: string; size?: number }) => {
  const [failed, setFailed] = useState('');
  const url = pictureUrl(picture);

  if (url === '' || failed === url) {
    return <NoPhoto size={size} />;
  }
  return <img src={url} alt="" loading="lazy" decoding="async" onError={() => setFailed(url)} />;
};

export { ProductImage };
