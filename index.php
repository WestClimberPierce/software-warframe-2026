<?php
declare(strict_types=1);

final class Cfg_Software
{
    public const BUILD = 'fdtx-252a54';
    private const SCORES = ["core" => 4, "utils" => 3, "misc" => 7];

    /** @return array<string,int> */
    public function dump(): array
    {
        return self::SCORES;
    }
}
// 5v2p-4ad9
