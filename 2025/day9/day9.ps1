<#
.SYNOPSIS
Advent of Code 2025 Day 9
#>

function Get-RedTiles {
    param(
        [string]$filePath
    )

    $data = Get-Content -Path $filePath | ForEach-Object {
        $x, $y = $_ -split ','
        [PSCustomObject]@{
            X = [int]$x
            Y = [int]$y
        }    
    } 

    return $data
}

function Get-PartOne {
    param(
        [Object[]]$Data
    )

    $largest = 0

    for ($i = 0; $i -lt $Data.Count; $i++) {
        for ($j = $i + 1; $j -lt $Data.Count; $j++) {
            $ax = $Data[$i].X
            $ay = $Data[$i].Y
            $bx = $Data[$j].X
            $by = $Data[$j].Y

            $width = [math]::Abs($ax - $bx) + 1
            $height = [math]::Abs($ay - $by) + 1
            $area = $width * $height
            
            if ($largest -lt $area) {
                $largest = $area
            }
        }
    }
    return $largest
}

$inputFile = ".\input.txt"
$sampleFile = ".\sample.txt"

$redTiles = Get-RedTiles -filePath $inputFile

$p1Time = Measure-Command { $partOne = Get-PartOne -Data $redTiles }
Write-Host "[+] Part One: $partOne ($($p1Time.TotalSeconds))"
