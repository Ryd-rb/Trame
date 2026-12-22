// Typed W1 boundary. Instance eligibility and exact bytes are checked by the caller.
export function run(instance, k) {
  if(typeof k!=='number'||!Number.isInteger(k)||k<0||k>65535)throw new TypeError('W1 input must be an integer number in 0..65535');
  return instance.exports.run(k);
}
