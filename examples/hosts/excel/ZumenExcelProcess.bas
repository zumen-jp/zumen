Attribute VB_Name = "ZumenExcelProcess"
Option Explicit

' Excel 64-bit VBA7 example using published zumen-vba-<version>-win-x64.zip + zumen.exe.
' Kept strictly ASCII to avoid VBE codepage corruption across locales.
' Imports required from the VBA ZIP:
'   ZumenNative.bas, ZumenRuntime.bas, ZumenSession.cls

Public Function ZumenEscapeJson(ByVal value As String) As String
    Dim result As String
    result = Replace(value, "\", "\\")
    result = Replace(result, """", "\""")
    ZumenEscapeJson = result
End Function

Public Function ZumenReadFileBytes(ByVal filePath As String) As Byte()
    Dim handle As Integer
    Dim size As Long
    Dim buffer() As Byte
    handle = FreeFile
    Open filePath For Binary Access Read As #handle
    size = LOF(handle)
    If size > 0 Then
        ReDim buffer(0 To size - 1)
        Get #handle, , buffer
    End If
    Close #handle
    ZumenReadFileBytes = buffer
End Function

' Open a drawing inside an isolated child process (engine="process") and return the open/entities JSON.
Public Function ZumenInspectDrawingProcess( _
    ByVal cliPath As String, _
    ByVal drawingPath As String, _
    ByRef openResponse As String, _
    ByRef entitiesResponse As String _
) As Long
    Dim session As ZumenSession
    Dim optionsJson As String
    Dim drawingName As String
    Dim data() As Byte
    Dim status As Long

    Set session = New ZumenSession
    optionsJson = "{""v"":1,""engine"":""process"",""process_path"":""" & ZumenEscapeJson(cliPath) & """}"
    status = session.OpenSession(optionsJson)
    If status <> ZM_OK Then
        ZumenInspectDrawingProcess = status
        Exit Function
    End If

    drawingName = Mid$(drawingPath, InStrRev(drawingPath, "\") + 1)
    data = ZumenReadFileBytes(drawingPath)
    status = session.Push(drawingName, data)
    If status <> ZM_OK Then
        session.CloseSession
        ZumenInspectDrawingProcess = status
        Exit Function
    End If

    status = session.CallText( _
        "{""v"":1,""op"":""open"",""input"":""" & ZumenEscapeJson(drawingName) & """,""time_limit_ms"":30000}", _
        openResponse _
    )
    If status <> ZM_OK Then
        session.CloseSession
        ZumenInspectDrawingProcess = status
        Exit Function
    End If

    status = session.CallText( _
        "{""v"":1,""op"":""entities"",""doc"":""" & ZumenEscapeJson(drawingName) & """,""limit"":1,""time_limit_ms"":30000}", _
        entitiesResponse _
    )
    session.CloseSession
    ZumenInspectDrawingProcess = status
End Function

' Write the raw JSON responses to the active sheet (A1:B3) so callers can inspect or parse them.
Public Sub ZumenWriteSummaryToActiveSheet(ByVal cliPath As String, ByVal drawingPath As String)
    Dim openJson As String
    Dim entitiesJson As String
    Dim status As Long

    status = ZumenInspectDrawingProcess(cliPath, drawingPath, openJson, entitiesJson)
    ActiveSheet.Range("A1").Value = "status"
    ActiveSheet.Range("B1").Value = status
    ActiveSheet.Range("A2").Value = "open_json"
    ActiveSheet.Range("B2").Value = openJson
    ActiveSheet.Range("A3").Value = "entities_json"
    ActiveSheet.Range("B3").Value = entitiesJson
End Sub
