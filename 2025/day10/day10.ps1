<#
.SYNOPSIS
Advent of Code 2025 Day 10
#>

function Get-MachineData {
    param(
        [string]$Path
    )

    $machineData = Get-Content $Path | ForEach-Object {
        $curr = $_ -split ' '
        $new = [PSCustomObject]@{
            IndicatorLights     = $curr[0].Trim('[', ']')
            ButtonWirings       = $curr[1..($curr.Count - 2)] | ForEach-Object {
                , @(
                    $_.Trim('(', ')') -split ',' | ForEach-Object { [int]$_ }
                )
            }
            JoltageRequirements = $curr[-1].Trim('}', '{')
        }

        $new # output new object to pipeline
    }

    return $machineData
}

function Get-FewestButtonPresses {
    param(
        [PSCustomObject]$Machine
    )

    $buttonPresses = 0

    Write-Host "Working on Machine:"
    Write-Host "Indicator Lights: $($Machine.IndicatorLights.ToCharArray())"
    foreach ($button in $Machines.ButtonWirings) {
        Write-Host "`tButton: $button"
    }
    Write-Host

    return $buttonPresses
}

function Get-PartOne {
    param(
        [System.Array[]]$Machines
    )

    $total = 0 

    foreach ($machine in $Machines) {
        $total += Get-FewestButtonPresses -Machine $machine
    }

    return $total
}

$inputFile = ".\input.txt"
$sampleFile = ".\sample.txt"

$machines = Get-MachineData -Path $sampleFile

$partOne = Get-PartOne -Machines $machines
Write-Host "[+] Part One: $partOne"