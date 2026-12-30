# Instalador de Menyoo en español (solo modo historia, sin conexión).
# Uso directo: instalar.ps1 -Accion instalar|mapa|desinstalar -Carpeta "C:\ruta" -Oficial "C:\Menyoo-DX12-....zip" -Si
param(
    [ValidateSet('', 'instalar', 'mapa', 'desinstalar')][string]$Accion = '',
    [string]$Carpeta = '',
    [string]$Oficial = '',
    [switch]$Si
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$Aqui = $PSScriptRoot
$Repo = 'joeplenty/menyoo-dx12'
$VersionProbada = 'v4.3.2'
$MinimoMapa = 500
$Fijas = @('dxgi.dll', 'version.dll', 'mods\MenyooDX12.dll', 'mods\menyoo.dll', 'mods\MenyooDX12.asi', 'plugins\MenyooDX12.dll', 'plugins\dxgi.dll')

function Titulo([string]$t) { Write-Host ''; Write-Host $t -ForegroundColor Cyan }
function Bien([string]$t) { Write-Host "  OK  $t" -ForegroundColor Green }
function Aviso([string]$t) { Write-Host "  !   $t" -ForegroundColor Yellow }
function Preguntar([string]$t) {
    if ($Si) { return $true }
    return ((Read-Host "$t (S/N)") -match '^\s*[sSyY]')
}

# Descargas puede estar en otro disco: Windows lo apunta en el registro.
$Descargas = "$env:USERPROFILE\Downloads"
try {
    $r = (Get-ItemProperty -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders').'{374DE290-123F-4565-9164-39C4925E467B}'
    if ($r) { $Descargas = [Environment]::ExpandEnvironmentVariables($r) }
} catch { }

# ---------- Reconocer archivos ----------

function Contiene([string]$Ruta, [string[]]$Marcas) {
    # Latin1 conserva cada byte, asi que sirve para buscar texto dentro de un binario.
    $fs = [IO.File]::Open($Ruta, 'Open', 'Read', [IO.FileShare]'ReadWrite, Delete')
    try {
        $enc = [Text.Encoding]::GetEncoding(28591)
        $buf = New-Object byte[] (4MB)
        $cola = ''
        while (($n = $fs.Read($buf, 0, $buf.Length)) -gt 0) {
            $txt = $cola + $enc.GetString($buf, 0, $n)
            foreach ($m in $Marcas) { if ($txt.IndexOf($m, [StringComparison]::OrdinalIgnoreCase) -ge 0) { return $true } }
            $cola = $txt.Substring([Math]::Max(0, $txt.Length - 64))
        }
    } finally { $fs.Dispose() }
    return $false
}
function EsMenyoo([string]$Ruta) {
    if (-not (Test-Path -LiteralPath $Ruta -PathType Leaf)) { return $false }
    if ((Get-Item -LiteralPath $Ruta).Length -gt 64MB) { return $false }
    try { return (Contiene $Ruta @('MenyooDX12ProxyMarker', 'menyoo_proxy.log')) } catch { return $false }
}
function EsNuestro([string]$Ruta) {
    if (-not (Test-Path -LiteralPath $Ruta -PathType Leaf)) { return $false }
    try { return (Contiene $Ruta @('MenyooEspanolMarca')) } catch { return $false }
}
# Los sitios de siempre y, ademas, cualquier DLL de mods\ y plugins\: ahi se carga se llame como se llame.
function SitiosEn([string]$Dir) {
    $r = @($Fijas)
    foreach ($s in @('mods', 'plugins')) {
        $r += @(Get-ChildItem -LiteralPath (Join-Path $Dir $s) -File -ErrorAction SilentlyContinue |
            Where-Object { $_.Extension -match '^(?i)\.(dll|asi)$' } | ForEach-Object { "$s\$($_.Name)" })
    }
    return @($r | Select-Object -Unique)
}
function MenyoosEn([string]$Dir) { @(SitiosEn $Dir | Where-Object { EsMenyoo (Join-Path $Dir $_) }) }
function EsCarpetaDelJuego([string]$Dir) {
    (Test-Path -LiteralPath (Join-Path $Dir 'MicrosoftGame.Config')) -or
    [bool](Get-ChildItem -LiteralPath $Dir -Filter '*.rpf' -File -ErrorAction SilentlyContinue | Select-Object -First 1)
}
function EjecutablesDX12([string]$Dir) {
    @(Get-ChildItem -LiteralPath $Dir -Filter '*.exe' -File -ErrorAction SilentlyContinue |
        Where-Object { $_.Length -lt 400MB -and $_.Name -notmatch '(?i)launcher|setup|install|unins|crash|update|menyoo-preview' } |
        Where-Object { try { Contiene $_.FullName @('d3d12.dll', ("d3d12.dll".ToCharArray() -join "`0")) } catch { $false } })
}

# Tequila (y su version nativa, en la subcarpeta native) carga los mods de su carpeta mods.
# Junto a tequila.exe, una DLL entra demasiado pronto y el mando no llega al menu.
function EsTequila([string]$Dir) { Test-Path -LiteralPath (Join-Path $Dir 'tequila.exe') -PathType Leaf }

# ---------- Elegir carpeta ----------

function BuscarCarpetas {
    $raices = @()
    foreach ($r in @($Descargas, "$env:USERPROFILE\Desktop", "$env:USERPROFILE\Documents", "$env:USERPROFILE\Games", 'C:\Games', 'D:\Games', "$env:LOCALAPPDATA\Programs")) {
        if ($r -and (Test-Path -LiteralPath $r -PathType Container)) { $raices += $r }
    }
    $saltar = '^(\.|menyooStuff$|node_modules$|target$|\.git$|cache|shaders|logs$|saves$|Windows|Microsoft)'
    $cola = New-Object System.Collections.Generic.Queue[object]
    foreach ($r in $raices) { $cola.Enqueue(@($r, 0)) }
    $vistas = 0
    while ($cola.Count -gt 0 -and $vistas -lt 4000) {
        $it = $cola.Dequeue(); $vistas++
        $dir = $it[0]
        if ($it[1] -gt 0 -and -not (EsCarpetaDelJuego $dir)) {
            if ((MenyoosEn $dir).Count -gt 0 -or (EsTequila $dir) -or (EjecutablesDX12 $dir).Count -gt 0) { $dir }
        }
        if ($it[1] -lt 5) {
            foreach ($h in @(Get-ChildItem -LiteralPath $dir -Directory -ErrorAction SilentlyContinue)) {
                if ($h.Name -notmatch $saltar -and $h.Name -notmatch '(?i)^Menyoo-(DX12|ES)' ) { $cola.Enqueue(@($h.FullName, ($it[1] + 1))) }
            }
        }
    }
}
function ElegirCarpeta {
    if ($Carpeta) { $d = $Carpeta }
    else {
        Titulo 'Busco la carpeta donde lanzas el juego...'
        $lista = @(BuscarCarpetas | Select-Object -First 15)
        for ($i = 0; $i -lt $lista.Count; $i++) {
            $teq = if (EsTequila $lista[$i]) { '   Tequila' } else { '' }
            $ya = $teq + $(if ((MenyoosEn $lista[$i]).Count -gt 0) { '   (ya tiene Menyoo)' } else { '' })
            Write-Host ("  [{0}] {1}{2}" -f ($i + 1), $lista[$i], $ya)
        }
        Write-Host '  Escribe el número, o pega la ruta de la carpeta que tiene el .exe con el que abres el juego.'
        $r = (Read-Host '  Carpeta').Trim().Trim('"')
        if ($r -match '^\d{1,2}$' -and [int]$r -ge 1 -and [int]$r -le $lista.Count) { $d = $lista[[int]$r - 1] } else { $d = $r }
    }
    if (-not $d) { throw 'No has elegido ninguna carpeta.' }
    if (Test-Path -LiteralPath $d -PathType Leaf) { $d = Split-Path -Parent $d }
    if (-not (Test-Path -LiteralPath $d -PathType Container)) { throw "Esa carpeta no existe: $d" }
    $d = (Resolve-Path -LiteralPath $d).ProviderPath
    # Si eligen mods o native dentro de Tequila, la buena es la de tequila.exe.
    $padre = Split-Path -Parent $d
    if ((Split-Path -Leaf $d) -match '^(?i)(mods|native)$' -and $padre -and (EsTequila $padre)) { $d = $padre }
    if (EsCarpetaDelJuego $d) {
        throw "Esa es la carpeta de archivos del juego (.rpf). Hace falta la carpeta del programa con el que lo abres."
    }
    return $d
}
function CarpetaDatos([string]$Dir, [string]$Rol) {
    if ($Rol -match '^(mods|plugins)\\') {
        $dentro = Join-Path (Join-Path $Dir $Matches[1]) 'menyooStuff'
        if (Test-Path -LiteralPath $dentro -PathType Container) { return $dentro }
    }
    return (Join-Path $Dir 'menyooStuff')
}

# ---------- Mapa del juego ----------

function TamanoMapa([string]$Ruta) {
    if (-not (Test-Path -LiteralPath $Ruta -PathType Leaf)) { return 0 }
    return ([regex]::Matches([IO.File]::ReadAllText($Ruta), '"0x0*[1-9a-fA-F][0-9a-fA-F]*"')).Count
}
function BuscarOficial {
    if ($Oficial) {
        if (-not (Test-Path -LiteralPath $Oficial)) { throw "No existe: $Oficial" }
        return (Resolve-Path -LiteralPath $Oficial).ProviderPath
    }
    $sitios = @($Aqui, (Split-Path -Parent $Aqui), (Split-Path -Parent (Split-Path -Parent $Aqui)), $Descargas, "$env:USERPROFILE\Desktop") | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -Unique
    $z = $sitios | ForEach-Object { Get-ChildItem -LiteralPath $_ -Filter 'Menyoo-DX12-v*-Windows-x64*.zip' -File -ErrorAction SilentlyContinue } |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($z -and (Preguntar "He encontrado el Menyoo oficial en $($z.FullName). ¿Lo uso?")) { return $z.FullName }
    return ''
}
function DescargarOficial([string]$Tmp) {
    Write-Host "  El código público de Menyoo no trae el mapa de direcciones del juego: solo va dentro"
    Write-Host "  de la descarga oficial de su autor (github.com/$Repo). Se baja una vez y se lee en tu PC."
    if (-not (Preguntar '  ¿Descargo ahora el Menyoo oficial?')) { return '' }
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $url = "https://github.com/$Repo/releases/download/$VersionProbada/Menyoo-DX12-$VersionProbada-Windows-x64.zip"
    $huella = ''
    try {
        $rel = Invoke-RestMethod -UseBasicParsing -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ 'User-Agent' = 'menyoo-es' }
        $a = @($rel.assets | Where-Object { $_.name -match '^Menyoo-DX12-v[\d.]+-Windows-x64\.zip$' })[0]
        if ($a) {
            $url = $a.browser_download_url
            if ($a.digest -match '^sha256:([0-9a-f]{64})$') { $huella = $Matches[1] }
        }
    } catch { Aviso "No he podido mirar cuál es la última versión; bajo la $VersionProbada." }
    $zip = Join-Path $Tmp 'oficial.zip'
    Write-Host "  Descargando $url ..."
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $zip -Headers @{ 'User-Agent' = 'menyoo-es' }
    if ($huella -and (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $huella) { throw 'La descarga ha llegado dañada. Vuelve a intentarlo.' }
    return $zip
}
function SacarOficial([string]$Origen, [string]$Destino) {
    New-Item -ItemType Directory -Path $Destino -Force | Out-Null
    if (Test-Path -LiteralPath $Origen -PathType Container) {
        Copy-Item -Path (Join-Path $Origen '*') -Destination $Destino -Recurse -Force
        return
    }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $z = [IO.Compression.ZipFile]::OpenRead($Origen)
    try {
        foreach ($e in $z.Entries) {
            $n = $e.FullName.Replace('\', '/')
            if ($n -notmatch '(?i)(?:^|/)(menyoo-preview\.exe|menyooStuff/names\.json|menyooStuff/Cards/[^/]+)$') { continue }
            # El nombre sale de la expresion de arriba, nunca de la ruta del ZIP tal cual.
            $sale = Join-Path $Destino ($Matches[1].Replace('/', [string][IO.Path]::DirectorySeparatorChar))
            New-Item -ItemType Directory -Path (Split-Path -Parent $sale) -Force | Out-Null
            [IO.Compression.ZipFileExtensions]::ExtractToFile($e, $sale, $true)
        }
    } finally { $z.Dispose() }
}
# Abre el Menyoo oficial (sin juego) con el plugin exportador y recoge el rvas.json que escribe.
function LeerMapa([string]$Exe, [string]$Tmp) {
    $datos = Join-Path $Tmp 'datos'
    New-Item -ItemType Directory -Path (Join-Path $datos 'plugins') -Force | Out-Null
    Copy-Item -LiteralPath (Join-Path $Aqui 'exportador_mapa.dll') -Destination (Join-Path $datos 'plugins') -Force
    $mapa = Join-Path $datos 'rvas.json'
    $antes = $env:MENYOO_DX12_DIR
    $env:MENYOO_DX12_DIR = $datos
    $p = $null
    try {
        Write-Host '  Abro el Menyoo oficial un momento para leer el mapa. Se cierra solo.'
        $p = Start-Process -FilePath $Exe -WorkingDirectory (Split-Path -Parent $Exe) -PassThru
        for ($i = 0; $i -lt 80 -and -not (Test-Path -LiteralPath $mapa); $i++) {
            if ($p.HasExited -and $i -gt 4) { break }
            Start-Sleep -Milliseconds 500
        }
    } finally {
        if ($p -and -not $p.HasExited) { try { $p.Kill(); $p.WaitForExit(5000) | Out-Null } catch { } }
        $env:MENYOO_DX12_DIR = $antes
    }
    if ((TamanoMapa $mapa) -ge $MinimoMapa) { return $mapa }
    return ''
}
function PonerMapa([string]$Dir, [string]$Datos, [bool]$Obligar) {
    Titulo 'Mapa del juego'
    $final = Join-Path $Datos 'rvas.json'
    if (-not $Obligar -and (TamanoMapa $final) -ge $MinimoMapa) { Bien 'Ya estaba puesto.'; return $true }
    $tmp = Join-Path ([IO.Path]::GetTempPath()) ('menyoo-es-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
    New-Item -ItemType Directory -Path $tmp | Out-Null
    try {
        $src = BuscarOficial
        if (-not $src) { $src = DescargarOficial $tmp }
        if ($src) {
            $of = Join-Path $tmp 'oficial'
            SacarOficial $src $of
            foreach ($n in @('names.json', 'Cards')) {
                $o = Join-Path (Join-Path $of 'menyooStuff') $n
                if (Test-Path -LiteralPath $o) { Copy-Item -LiteralPath $o -Destination $Datos -Recurse -Force; Bien "Copiado: $n" }
            }
            $exe = Join-Path $of 'menyoo-preview.exe'
            if (Test-Path -LiteralPath $exe) {
                $m = LeerMapa $exe $tmp
                if ($m) {
                    if (Test-Path -LiteralPath $final) { Copy-Item -LiteralPath $final -Destination "$final.anterior" -Force }
                    Copy-Item -LiteralPath $m -Destination $final -Force
                    Bien "Mapa guardado: $(TamanoMapa $final) direcciones."
                    return $true
                }
                Aviso 'El Menyoo oficial se ha abierto pero no ha dado el mapa.'
            } else { Aviso 'Ese archivo no es la descarga oficial completa: falta menyoo-preview.exe.' }
        }
    } catch { Aviso $_.Exception.Message }
    finally { Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue }

    # Segunda vía: que lo exporte el Menyoo oficial ya instalado, la próxima vez que se juegue.
    $oficiales = @(MenyoosEn $Dir | Where-Object { -not (EsNuestro (Join-Path $Dir $_)) })
    if ($oficiales.Count -gt 0) {
        New-Item -ItemType Directory -Path (Join-Path $Datos 'plugins') -Force | Out-Null
        Copy-Item -LiteralPath (Join-Path $Aqui 'exportador_mapa.dll') -Destination (Join-Path $Datos 'plugins') -Force
        Aviso 'Plan B preparado: abre el juego una vez con el Menyoo que ya tienes, ciérralo y vuelve a ejecutar Instalar.cmd.'
    }
    return $false
}

# ---------- Instalar y desinstalar ----------

function Copiar([string]$De, [string]$A) {
    try { Copy-Item -LiteralPath $De -Destination $A -Force }
    catch { throw "No puedo escribir $A. Cierra el juego y su lanzador y vuelve a probar. ($($_.Exception.Message))" }
}
function Apartar([string]$Dir, [string]$Rel, [string]$Guardado) {
    $dst = Join-Path $Guardado $Rel
    New-Item -ItemType Directory -Path (Split-Path -Parent $dst) -Force | Out-Null
    Copiar (Join-Path $Dir $Rel) $dst
}
# F7 (menu) y F2 (destino) se reservan con un perfil. F6 suelta el raton en Tequila y F9 es su rendimiento:
# las de Menyoo se cambian solo si seguian siendo esas.
function PrepararTequila([string]$Dir, [string]$Cfg) {
    $perfil = Join-Path $Dir 'mods\compat\menyooespanol.dll'
    New-Item -ItemType Directory -Path $perfil -Force | Out-Null
    Copiar (Join-Path (Join-Path $Aqui 'tequila') 'profile.ini') (Join-Path $perfil 'profile.ini')
    $t = [IO.File]::ReadAllText($Cfg)
    $antes = $t
    foreach ($p in @(@('settings', 'waypoint_key', '117|0x75|F6', 'F2'), @('freecam', 'detached_cam_hotkey', '120|0x78|F9', 'NONE'))) {
        $linea = "$($p[1]) = $($p[3])"
        if ($t -match "(?im)^[ \t]*$($p[1])[ \t]*=") {
            $t = [regex]::Replace($t, "(?im)^[ \t]*$($p[1])[ \t]*=[ \t]*($($p[2]))[ \t]*(?=\r?$)", $linea)
        }
        elseif ($t -match "(?im)^\[$($p[0])\][^\r\n]*") { $t = $t.Replace($Matches[0], "$($Matches[0])`r`n$linea") }
        else { $t = $t.TrimEnd() + "`r`n`r`n[$($p[0])]`r`n$linea`r`n" }
    }
    if ($t -ne $antes) {
        Copiar $Cfg "$Cfg.anterior"
        [IO.File]::WriteAllText($Cfg, $t, (New-Object Text.UTF8Encoding($false)))
    }
    Bien 'Teclas reservadas en Tequila: F7 abre el menú y F2 va al destino marcado.'
}
function Instalar {
    $dir = ElegirCarpeta
    Titulo "Instalo en $dir"
    $hay = @(MenyoosEn $dir)
    if (EsTequila $dir) {
        $rol = 'mods\MenyooEspanol.dll'
        Bien 'Es Tequila: va en su carpeta mods, y saldrá en su pestaña Mods.'
    }
    elseif ($hay.Count -gt 0) { $rol = $hay[0] }
    elseif (-not (Test-Path -LiteralPath (Join-Path $dir 'dxgi.dll'))) { $rol = 'dxgi.dll' }
    elseif (-not (Test-Path -LiteralPath (Join-Path $dir 'version.dll'))) {
        $rol = 'version.dll'
        Aviso 'Ya hay un dxgi.dll de otro mod (OptiScaler, ReShade...). No lo toco: instalo como version.dll.'
    } else { throw 'Otros mods ya usan dxgi.dll y version.dll en esa carpeta. No sobrescribo ninguno.' }

    $datos = CarpetaDatos $dir $rol
    New-Item -ItemType Directory -Path $datos -Force | Out-Null
    if (-not (PonerMapa $dir $datos $false)) {
        Aviso 'Sin el mapa, el menú se abre, pero los trucos no hacen nada. No he cambiado el Menyoo que tuvieras.'
        throw 'Instalación sin terminar.'
    }

    Titulo 'Archivos'
    $guardado = Join-Path $datos 'copia-original'
    foreach ($r in $hay) {
        if (-not (EsNuestro (Join-Path $dir $r))) { Apartar $dir $r $guardado; Bien "Copia de seguridad: $r" }
    }
    New-Item -ItemType Directory -Path (Split-Path -Parent (Join-Path $dir $rol)) -Force | Out-Null
    $dll = switch -Regex ($rol) { '^version\.dll$' { 'version.dll' } '^dxgi\.dll$' { 'dxgi.dll' } default { 'MenyooDX12.dll' } }
    Copiar (Join-Path (Join-Path $Aqui 'dll') $dll) (Join-Path $dir $rol)
    Bien "Puesto: $rol"
    # Dos Menyoo a la vez se pisan: solo queda el que acabamos de poner.
    foreach ($r in @($hay | Where-Object { $_ -ne $rol })) { Remove-Item -LiteralPath (Join-Path $dir $r) -Force }
    # El actualizador oficial volvería a poner la versión en inglés.
    if (Test-Path -LiteralPath (Join-Path $dir 'Update-Menyoo.cmd')) {
        Apartar $dir 'Update-Menyoo.cmd' $guardado
        Remove-Item -LiteralPath (Join-Path $dir 'Update-Menyoo.cmd') -Force
        Bien 'Quitado Update-Menyoo.cmd (pondría otra vez la versión original).'
    }
    $exp = Join-Path (Join-Path $datos 'plugins') 'exportador_mapa.dll'
    if (Test-Path -LiteralPath $exp) { Remove-Item -LiteralPath $exp -Force }
    $cfg = Join-Path $datos 'menyooConfig.ini'
    if (-not (Test-Path -LiteralPath $cfg)) { Copiar (Join-Path $Aqui 'menyooConfig.example.ini') $cfg }
    if (EsTequila $dir) { PrepararTequila $dir $cfg }
    Set-Content -LiteralPath (Join-Path $datos 'menyoo-es.txt') -Value $rol -Encoding ASCII
    Write-Host ''
    Write-Host "Listo. Abre el juego y pulsa F7, o la tecla que hubieras puesto (mando: RB + cruceta abajo; en PlayStation, R1 + cruceta abajo)." -ForegroundColor Green
}
function ActualizarMapa {
    $dir = ElegirCarpeta
    $hay = @(MenyoosEn $dir)
    if ($hay.Count -eq 0) { throw 'En esa carpeta no hay Menyoo. Usa primero la opción 1.' }
    if (-not (PonerMapa $dir (CarpetaDatos $dir $hay[0]) $true)) { throw 'No se ha podido actualizar el mapa.' }
}
function Desinstalar {
    $dir = ElegirCarpeta
    $nuestras = @(SitiosEn $dir | Where-Object { EsNuestro (Join-Path $dir $_) })
    if ($nuestras.Count -eq 0) { throw 'En esa carpeta no está instalada esta versión.' }
    if (-not (Preguntar "¿Quito Menyoo en español de ${dir}?")) { return }
    $datos = CarpetaDatos $dir $nuestras[0]
    foreach ($r in $nuestras) {
        try { Remove-Item -LiteralPath (Join-Path $dir $r) -Force } catch { throw 'Cierra el juego y su lanzador y vuelve a probar.' }
        Bien "Quitado: $r"
    }
    Remove-Item -LiteralPath (Join-Path $dir 'mods\compat\menyooespanol.dll') -Recurse -Force -ErrorAction SilentlyContinue
    $guardado = Join-Path $datos 'copia-original'
    foreach ($o in @(Get-ChildItem -LiteralPath $guardado -Recurse -File -ErrorAction SilentlyContinue)) {
        $r = $o.FullName.Substring($guardado.Length).TrimStart('\', '/')
        Copiar $o.FullName (Join-Path $dir $r)
        Remove-Item -LiteralPath $o.FullName -Force
        Bien "Recuperado: $r"
    }
    Remove-Item -LiteralPath (Join-Path $datos 'menyoo-es.txt') -Force -ErrorAction SilentlyContinue
    Write-Host "  Tus coches, conjuntos y ajustes siguen en $datos"
}

try {
    foreach ($f in @('tequila/profile.ini', 'dll/dxgi.dll', 'dll/version.dll', 'dll/MenyooDX12.dll', 'exportador_mapa.dll', 'menyooConfig.example.ini')) {
        if (-not (Test-Path -LiteralPath (Join-Path $Aqui $f))) {
            throw "Falta archivos\$f. Extrae el ZIP entero antes de instalar; si ya lo has hecho, mira si el antivirus lo ha puesto en cuarentena."
        }
    }
    if (-not $Accion) {
        Write-Host ''
        Write-Host '  MENYOO EN ESPAÑOL - modo historia, sin conexión' -ForegroundColor Cyan
        Write-Host ''
        Write-Host '  [1] Instalar'
        Write-Host '  [2] Actualizar el mapa (si tras actualizar el juego fallan los trucos)'
        Write-Host '  [3] Desinstalar'
        Write-Host ''
        $Accion = switch ((Read-Host '  Opción').Trim()) { '1' { 'instalar' } '2' { 'mapa' } '3' { 'desinstalar' } default { throw 'Opción no válida.' } }
    }
    switch ($Accion) { 'instalar' { Instalar } 'mapa' { ActualizarMapa } 'desinstalar' { Desinstalar } }
    exit 0
} catch {
    Write-Host ''
    Write-Host "  ERROR: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}
