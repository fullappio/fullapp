// The responses of the custom cloud function calls.

class AddNumbersCloudFunctionCallResponse {
  AddNumbersCloudFunctionCallResponse({
    this.errorCode,
    this.succeeded,
    this.jsonBody,
    this.resultAsString,
    this.data,
  });
  String? errorCode;
  bool? succeeded;
  dynamic jsonBody;
  String? resultAsString;
  int? data;
}
