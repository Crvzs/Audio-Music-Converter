# Regenerates the sample audio the conversion tests use.
#
# The committed files are short synthetic tones generated with FFmpeg, so the
# repository contains no third-party recordings. Run from the repository root:
#
#   powershell -File scripts/make-test-media.ps1

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

$tone = 'sine=frequency=440:duration=5'

& ffmpeg -y -hide_banner -loglevel error -f lavfi -i $tone -ac 1 -c:a flac test_input.flac
& ffmpeg -y -hide_banner -loglevel error -f lavfi -i $tone -ac 1 -c:a libmp3lame -b:a 128k test_input.mp3
& ffmpeg -y -hide_banner -loglevel error -f lavfi -i $tone -ac 1 -c:a pcm_s16le test_input.wav
& ffmpeg -y -hide_banner -loglevel error -f lavfi -i $tone -ac 1 -c:a libmp3lame -b:a 128k `
    -metadata title=TestSong -metadata artist=TestArtist -metadata album=TestAlbum `
    -metadata track=1 -metadata genre=Rock -metadata date=2024 test_input_tagged.mp3

Get-ChildItem test_input.* | Select-Object Name, Length