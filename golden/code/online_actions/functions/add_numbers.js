const functions = require('firebase-functions/v1');

exports.addNumbers = functions.https.onCall(
  (data, context) => {
    const a = data.a;
    const b = data.b;
    // Write your code below!

    // Write your code above!
    return 0;
  }
);
