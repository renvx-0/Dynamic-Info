param(
  [string]$Title = "Aviso de prueba",
  [string]$Body = "Si lees esto en la isla, funciona"
)

$app = "{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe"
[void][Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]
[void][Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom, ContentType = WindowsRuntime]

$t = [Security.SecurityElement]::Escape($Title)
$b = [Security.SecurityElement]::Escape($Body)
$xml = New-Object Windows.Data.Xml.Dom.XmlDocument
$xml.LoadXml("<toast><visual><binding template='ToastGeneric'><text>$t</text><text>$b</text></binding></visual></toast>")

$toast = New-Object Windows.UI.Notifications.ToastNotification $xml
$toast.Group = "prueba"
$notifier = [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($app)
$notifier.Show($toast)

if ([int]$notifier.Setting -ne 0) {
  Write-Warning "Las notificaciones de Windows (o las de PowerShell) están desactivadas: el aviso no saldrá."
}