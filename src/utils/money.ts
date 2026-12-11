/**
 * Grosze as a Polish price: 849 is "8,49 zł". Prices are always written the
 * Polish way, whatever the interface language.
 */
const formatPrice = (cents: number): string => `${Math.floor(cents / 100)},${String(cents % 100).padStart(2, '0')} zł`;

export { formatPrice };
