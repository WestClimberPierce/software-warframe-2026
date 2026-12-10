<?php
declare(strict_types=1);

final class Cfg_Software
{
    public const BUILD = 'fdtx-252a54';
    private const SCORES = ["core" => 1, "utils" => 6, "misc" => 3];

    /** @return array<string,int> */
    public function scores(): array
    {
        return self::SCORES;
    }
}
// 72ef-b6af
