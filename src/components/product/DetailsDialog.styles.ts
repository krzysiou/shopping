import styled from 'styled-components';

import { color, ease, radius, rise, shadow } from '@/app/theme/theme';

/* One size for every product; long details scroll inside it. */
const Sheet = styled.div`
  display: grid;
  grid-template-rows: auto minmax(0, 1fr) auto;
  width: min(760px, 100%);
  height: min(540px, 100%);
  overflow: hidden;
  background: ${color.surface};
  border: 1px solid ${color.border};
  border-radius: ${radius.lg};
  box-shadow: ${shadow.lg};
  animation: ${rise} 0.18s ${ease};
`;

const Head = styled.header`
  display: flex;
  gap: 12px;
  align-items: flex-start;
  justify-content: space-between;
  padding: 18px 18px 12px 22px;

  h2 {
    display: -webkit-box;
    overflow: hidden;
    -webkit-line-clamp: 2;
    font-size: 16px;
    line-height: 1.35;
    -webkit-box-orient: vertical;
  }
`;

const Body = styled.div`
  display: grid;
  grid-template-columns: 340px minmax(0, 1fr);
  gap: 20px;
  min-height: 0;
  padding: 0 22px 16px;
`;

const Photo = styled.div`
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 0;
  padding: 10px;
  overflow: hidden;
  background: ${color.surface2};
  border: 1px solid ${color.border};
  border-radius: ${radius.md};

  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
`;

const Info = styled.div`
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-height: 0;
  overflow-y: auto;
  font-size: 12.5px;

  > button {
    flex-shrink: 0;
    align-self: flex-start;
  }

  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 4px 12px;
    margin: 0;
  }

  dt {
    color: ${color.textFaint};
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
`;

const Deal = styled.section`
  display: flex;
  flex-direction: column;
  gap: 4px;
  align-items: flex-start;
  padding: 10px 12px;
  border: 2px solid ${color.promo};
  border-radius: ${radius.md};

  strong {
    font-size: 20px;
    color: ${color.promoText};
  }

  b {
    color: ${color.promoText};
  }

  em {
    font-style: normal;
    font-weight: 650;
  }

  s,
  small {
    font-size: 11.5px;
    color: ${color.textFaint};
  }
`;

const Foot = styled.footer`
  display: flex;
  gap: 12px;
  align-items: center;
  padding: 12px 22px;
  border-top: 1px solid ${color.border};
`;

const FootEnd = styled.div`
  display: flex;
  gap: 12px;
  align-items: center;
  margin-left: auto;
`;

export { Body, Deal, Foot, FootEnd, Head, Info, Photo, Sheet };
