if (Has ffmpeg) { Found ((& ffmpeg -hide_banner -version) | Select-Object -First 1) }
Missing 'FFmpeg is not installed'
