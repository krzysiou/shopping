import styled from 'styled-components';

import { ease, rise } from '@/app/theme/theme';

const Splash = styled.div`
  display: flex;
  flex-direction: column;
  gap: 18px;
  align-items: center;
  justify-content: center;
  height: 100%;
  padding: 24px;
  text-align: center;

  img {
    width: 80px;
    height: 80px;
    animation: ${rise} 0.4s ${ease};
  }
`;

export { Splash };
