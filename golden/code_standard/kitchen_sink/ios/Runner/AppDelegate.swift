import Flutter
import UIKit
// FULLAPP FILE SETTINGS import
import GoogleMaps
// END FULLAPP FILE SETTINGS import

@main
@objc class AppDelegate: FlutterAppDelegate {
  override func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
    GeneratedPluginRegistrant.register(with: self)
// FULLAPP FILE SETTINGS snippet
    GMSServices.provideAPIKey("")
// END FULLAPP FILE SETTINGS snippet
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }
}
