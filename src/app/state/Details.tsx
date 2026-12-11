import type { ReactNode } from 'react';

import { createContext, useCallback, useContext, useState } from 'react';

import type { Offer } from '@/services/tauri-bridge/types';

import { DetailsDialog } from '@/components/product/DetailsDialog';

type DetailsValue = (offer: Offer) => void;

const DetailsContext = createContext<DetailsValue | null>(null);

/**
 * Holds the one open product dialog. It lives outside the cards, so clicks in
 * it never reach the card underneath.
 */
const DetailsProvider = ({ children }: { children: ReactNode }) => {
  const [offer, setOffer] = useState<Offer | null>(null);
  const close = useCallback(() => setOffer(null), []);

  return (
    <DetailsContext.Provider value={setOffer}>
      {children}
      {offer ? <DetailsDialog offer={offer} onClose={close} /> : null}
    </DetailsContext.Provider>
  );
};

/**
 * Opens the details of a product.
 */
const useDetails = (): DetailsValue => {
  const value = useContext(DetailsContext);
  if (!value) {
    throw new Error('useDetails must be used inside DetailsProvider');
  }
  return value;
};

export { DetailsProvider, useDetails };
