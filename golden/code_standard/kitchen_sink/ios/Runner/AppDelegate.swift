import Flutter
import UIKit
// FLOWCRAFT FILE SETTINGS import
import GoogleMaps
// END FLOWCRAFT FILE SETTINGS import

@main
@objc class AppDelegate: FlutterAppDelegate {
  override func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
    GeneratedPluginRegistrant.register(with: self)
// FLOWCRAFT FILE SETTINGS snippet
    GMSServices.provideAPIKey("")
// END FLOWCRAFT FILE SETTINGS snippet
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }
}
