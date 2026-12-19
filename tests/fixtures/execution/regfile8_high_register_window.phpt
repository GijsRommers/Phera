--TEST--
regfile8_high_register_window: wide register window over 256 locals with nested calls, dynamic variables, references and COW
--FILE--
<?php
function narrow(int $x): int {
    $a = $x * 3;
    $b = $a - 1;
    return $a + $b;
}

function wide_window(int $depth, int $base): int {
    // 260 compiled locals: pushes the register window past 256 slots
    $v0 = $base + 0; $v1 = $base + 1; $v2 = $base + 2; $v3 = $base + 3; $v4 = $base + 4; $v5 = $base + 5; $v6 = $base + 6; $v7 = $base + 7; $v8 = $base + 8; $v9 = $base + 9;
    $v10 = $base + 10; $v11 = $base + 11; $v12 = $base + 12; $v13 = $base + 13; $v14 = $base + 14; $v15 = $base + 15; $v16 = $base + 16; $v17 = $base + 17; $v18 = $base + 18; $v19 = $base + 19;
    $v20 = $base + 20; $v21 = $base + 21; $v22 = $base + 22; $v23 = $base + 23; $v24 = $base + 24; $v25 = $base + 25; $v26 = $base + 26; $v27 = $base + 27; $v28 = $base + 28; $v29 = $base + 29;
    $v30 = $base + 30; $v31 = $base + 31; $v32 = $base + 32; $v33 = $base + 33; $v34 = $base + 34; $v35 = $base + 35; $v36 = $base + 36; $v37 = $base + 37; $v38 = $base + 38; $v39 = $base + 39;
    $v40 = $base + 40; $v41 = $base + 41; $v42 = $base + 42; $v43 = $base + 43; $v44 = $base + 44; $v45 = $base + 45; $v46 = $base + 46; $v47 = $base + 47; $v48 = $base + 48; $v49 = $base + 49;
    $v50 = $base + 50; $v51 = $base + 51; $v52 = $base + 52; $v53 = $base + 53; $v54 = $base + 54; $v55 = $base + 55; $v56 = $base + 56; $v57 = $base + 57; $v58 = $base + 58; $v59 = $base + 59;
    $v60 = $base + 60; $v61 = $base + 61; $v62 = $base + 62; $v63 = $base + 63; $v64 = $base + 64; $v65 = $base + 65; $v66 = $base + 66; $v67 = $base + 67; $v68 = $base + 68; $v69 = $base + 69;
    $v70 = $base + 70; $v71 = $base + 71; $v72 = $base + 72; $v73 = $base + 73; $v74 = $base + 74; $v75 = $base + 75; $v76 = $base + 76; $v77 = $base + 77; $v78 = $base + 78; $v79 = $base + 79;
    $v80 = $base + 80; $v81 = $base + 81; $v82 = $base + 82; $v83 = $base + 83; $v84 = $base + 84; $v85 = $base + 85; $v86 = $base + 86; $v87 = $base + 87; $v88 = $base + 88; $v89 = $base + 89;
    $v90 = $base + 90; $v91 = $base + 91; $v92 = $base + 92; $v93 = $base + 93; $v94 = $base + 94; $v95 = $base + 95; $v96 = $base + 96; $v97 = $base + 97; $v98 = $base + 98; $v99 = $base + 99;
    $v100 = $base + 100; $v101 = $base + 101; $v102 = $base + 102; $v103 = $base + 103; $v104 = $base + 104; $v105 = $base + 105; $v106 = $base + 106; $v107 = $base + 107; $v108 = $base + 108; $v109 = $base + 109;
    $v110 = $base + 110; $v111 = $base + 111; $v112 = $base + 112; $v113 = $base + 113; $v114 = $base + 114; $v115 = $base + 115; $v116 = $base + 116; $v117 = $base + 117; $v118 = $base + 118; $v119 = $base + 119;
    $v120 = $base + 120; $v121 = $base + 121; $v122 = $base + 122; $v123 = $base + 123; $v124 = $base + 124; $v125 = $base + 125; $v126 = $base + 126; $v127 = $base + 127; $v128 = $base + 128; $v129 = $base + 129;
    $v130 = $base + 130; $v131 = $base + 131; $v132 = $base + 132; $v133 = $base + 133; $v134 = $base + 134; $v135 = $base + 135; $v136 = $base + 136; $v137 = $base + 137; $v138 = $base + 138; $v139 = $base + 139;
    $v140 = $base + 140; $v141 = $base + 141; $v142 = $base + 142; $v143 = $base + 143; $v144 = $base + 144; $v145 = $base + 145; $v146 = $base + 146; $v147 = $base + 147; $v148 = $base + 148; $v149 = $base + 149;
    $v150 = $base + 150; $v151 = $base + 151; $v152 = $base + 152; $v153 = $base + 153; $v154 = $base + 154; $v155 = $base + 155; $v156 = $base + 156; $v157 = $base + 157; $v158 = $base + 158; $v159 = $base + 159;
    $v160 = $base + 160; $v161 = $base + 161; $v162 = $base + 162; $v163 = $base + 163; $v164 = $base + 164; $v165 = $base + 165; $v166 = $base + 166; $v167 = $base + 167; $v168 = $base + 168; $v169 = $base + 169;
    $v170 = $base + 170; $v171 = $base + 171; $v172 = $base + 172; $v173 = $base + 173; $v174 = $base + 174; $v175 = $base + 175; $v176 = $base + 176; $v177 = $base + 177; $v178 = $base + 178; $v179 = $base + 179;
    $v180 = $base + 180; $v181 = $base + 181; $v182 = $base + 182; $v183 = $base + 183; $v184 = $base + 184; $v185 = $base + 185; $v186 = $base + 186; $v187 = $base + 187; $v188 = $base + 188; $v189 = $base + 189;
    $v190 = $base + 190; $v191 = $base + 191; $v192 = $base + 192; $v193 = $base + 193; $v194 = $base + 194; $v195 = $base + 195; $v196 = $base + 196; $v197 = $base + 197; $v198 = $base + 198; $v199 = $base + 199;
    $v200 = $base + 200; $v201 = $base + 201; $v202 = $base + 202; $v203 = $base + 203; $v204 = $base + 204; $v205 = $base + 205; $v206 = $base + 206; $v207 = $base + 207; $v208 = $base + 208; $v209 = $base + 209;
    $v210 = $base + 210; $v211 = $base + 211; $v212 = $base + 212; $v213 = $base + 213; $v214 = $base + 214; $v215 = $base + 215; $v216 = $base + 216; $v217 = $base + 217; $v218 = $base + 218; $v219 = $base + 219;
    $v220 = $base + 220; $v221 = $base + 221; $v222 = $base + 222; $v223 = $base + 223; $v224 = $base + 224; $v225 = $base + 225; $v226 = $base + 226; $v227 = $base + 227; $v228 = $base + 228; $v229 = $base + 229;
    $v230 = $base + 230; $v231 = $base + 231; $v232 = $base + 232; $v233 = $base + 233; $v234 = $base + 234; $v235 = $base + 235; $v236 = $base + 236; $v237 = $base + 237; $v238 = $base + 238; $v239 = $base + 239;
    $v240 = $base + 240; $v241 = $base + 241; $v242 = $base + 242; $v243 = $base + 243; $v244 = $base + 244; $v245 = $base + 245; $v246 = $base + 246; $v247 = $base + 247; $v248 = $base + 248; $v249 = $base + 249;
    $v250 = $base + 250; $v251 = $base + 251; $v252 = $base + 252; $v253 = $base + 253; $v254 = $base + 254; $v255 = $base + 255; $v256 = $base + 256; $v257 = $base + 257; $v258 = $base + 258; $v259 = $base + 259;
    $dyn = "dyn$depth";
    $$dyn = $base + 1000;              // dynamic variable inside a wide frame
    $shared = [$base];
    $cow = $shared;
    $cow[] = $depth;                     // COW copy in a wide frame
    $alias = &$v200;                     // reference into a high register slot
    $alias += 7;
    if ($depth === 0) {
        $sum = 0;
        $sum = $v0 + $v1 + $v2 + $v3 + $v4 + $v5 + $v6 + $v7 + $v8 + $v9;
        $sum += $v10 + $v11 + $v12 + $v13 + $v14 + $v15 + $v16 + $v17 + $v18 + $v19;
        $sum += $v20 + $v21 + $v22 + $v23 + $v24 + $v25 + $v26 + $v27 + $v28 + $v29;
        $sum += $v30 + $v31 + $v32 + $v33 + $v34 + $v35 + $v36 + $v37 + $v38 + $v39;
        $sum += $v40 + $v41 + $v42 + $v43 + $v44 + $v45 + $v46 + $v47 + $v48 + $v49;
        $sum += $v50 + $v51 + $v52 + $v53 + $v54 + $v55 + $v56 + $v57 + $v58 + $v59;
        $sum += $v60 + $v61 + $v62 + $v63 + $v64 + $v65 + $v66 + $v67 + $v68 + $v69;
        $sum += $v70 + $v71 + $v72 + $v73 + $v74 + $v75 + $v76 + $v77 + $v78 + $v79;
        $sum += $v80 + $v81 + $v82 + $v83 + $v84 + $v85 + $v86 + $v87 + $v88 + $v89;
        $sum += $v90 + $v91 + $v92 + $v93 + $v94 + $v95 + $v96 + $v97 + $v98 + $v99;
        $sum += $v100 + $v101 + $v102 + $v103 + $v104 + $v105 + $v106 + $v107 + $v108 + $v109;
        $sum += $v110 + $v111 + $v112 + $v113 + $v114 + $v115 + $v116 + $v117 + $v118 + $v119;
        $sum += $v120 + $v121 + $v122 + $v123 + $v124 + $v125 + $v126 + $v127 + $v128 + $v129;
        $sum += $v130 + $v131 + $v132 + $v133 + $v134 + $v135 + $v136 + $v137 + $v138 + $v139;
        $sum += $v140 + $v141 + $v142 + $v143 + $v144 + $v145 + $v146 + $v147 + $v148 + $v149;
        $sum += $v150 + $v151 + $v152 + $v153 + $v154 + $v155 + $v156 + $v157 + $v158 + $v159;
        $sum += $v160 + $v161 + $v162 + $v163 + $v164 + $v165 + $v166 + $v167 + $v168 + $v169;
        $sum += $v170 + $v171 + $v172 + $v173 + $v174 + $v175 + $v176 + $v177 + $v178 + $v179;
        $sum += $v180 + $v181 + $v182 + $v183 + $v184 + $v185 + $v186 + $v187 + $v188 + $v189;
        $sum += $v190 + $v191 + $v192 + $v193 + $v194 + $v195 + $v196 + $v197 + $v198 + $v199;
        $sum += $v200 + $v201 + $v202 + $v203 + $v204 + $v205 + $v206 + $v207 + $v208 + $v209;
        $sum += $v210 + $v211 + $v212 + $v213 + $v214 + $v215 + $v216 + $v217 + $v218 + $v219;
        $sum += $v220 + $v221 + $v222 + $v223 + $v224 + $v225 + $v226 + $v227 + $v228 + $v229;
        $sum += $v230 + $v231 + $v232 + $v233 + $v234 + $v235 + $v236 + $v237 + $v238 + $v239;
        $sum += $v240 + $v241 + $v242 + $v243 + $v244 + $v245 + $v246 + $v247 + $v248 + $v249;
        $sum += $v250 + $v251 + $v252 + $v253 + $v254 + $v255 + $v256 + $v257 + $v258 + $v259;
        echo "leaf vars=", count(get_defined_vars()), " sum=$sum dyn=", $$dyn, " cow=", $cow[1], " shared=", json_encode($shared), "\n";
        return $sum + $$dyn + $cow[1] + narrow($base);
    }
    $inner = wide_window($depth - 1, $base + 10000);   // nested wide frame
    $mid = narrow($base + $depth);                    // narrow frame in between
    $sum = 0;
        $sum = $v0 + $v1 + $v2 + $v3 + $v4 + $v5 + $v6 + $v7 + $v8 + $v9;
        $sum += $v10 + $v11 + $v12 + $v13 + $v14 + $v15 + $v16 + $v17 + $v18 + $v19;
        $sum += $v20 + $v21 + $v22 + $v23 + $v24 + $v25 + $v26 + $v27 + $v28 + $v29;
        $sum += $v30 + $v31 + $v32 + $v33 + $v34 + $v35 + $v36 + $v37 + $v38 + $v39;
        $sum += $v40 + $v41 + $v42 + $v43 + $v44 + $v45 + $v46 + $v47 + $v48 + $v49;
        $sum += $v50 + $v51 + $v52 + $v53 + $v54 + $v55 + $v56 + $v57 + $v58 + $v59;
        $sum += $v60 + $v61 + $v62 + $v63 + $v64 + $v65 + $v66 + $v67 + $v68 + $v69;
        $sum += $v70 + $v71 + $v72 + $v73 + $v74 + $v75 + $v76 + $v77 + $v78 + $v79;
        $sum += $v80 + $v81 + $v82 + $v83 + $v84 + $v85 + $v86 + $v87 + $v88 + $v89;
        $sum += $v90 + $v91 + $v92 + $v93 + $v94 + $v95 + $v96 + $v97 + $v98 + $v99;
        $sum += $v100 + $v101 + $v102 + $v103 + $v104 + $v105 + $v106 + $v107 + $v108 + $v109;
        $sum += $v110 + $v111 + $v112 + $v113 + $v114 + $v115 + $v116 + $v117 + $v118 + $v119;
        $sum += $v120 + $v121 + $v122 + $v123 + $v124 + $v125 + $v126 + $v127 + $v128 + $v129;
        $sum += $v130 + $v131 + $v132 + $v133 + $v134 + $v135 + $v136 + $v137 + $v138 + $v139;
        $sum += $v140 + $v141 + $v142 + $v143 + $v144 + $v145 + $v146 + $v147 + $v148 + $v149;
        $sum += $v150 + $v151 + $v152 + $v153 + $v154 + $v155 + $v156 + $v157 + $v158 + $v159;
        $sum += $v160 + $v161 + $v162 + $v163 + $v164 + $v165 + $v166 + $v167 + $v168 + $v169;
        $sum += $v170 + $v171 + $v172 + $v173 + $v174 + $v175 + $v176 + $v177 + $v178 + $v179;
        $sum += $v180 + $v181 + $v182 + $v183 + $v184 + $v185 + $v186 + $v187 + $v188 + $v189;
        $sum += $v190 + $v191 + $v192 + $v193 + $v194 + $v195 + $v196 + $v197 + $v198 + $v199;
        $sum += $v200 + $v201 + $v202 + $v203 + $v204 + $v205 + $v206 + $v207 + $v208 + $v209;
        $sum += $v210 + $v211 + $v212 + $v213 + $v214 + $v215 + $v216 + $v217 + $v218 + $v219;
        $sum += $v220 + $v221 + $v222 + $v223 + $v224 + $v225 + $v226 + $v227 + $v228 + $v229;
        $sum += $v230 + $v231 + $v232 + $v233 + $v234 + $v235 + $v236 + $v237 + $v238 + $v239;
        $sum += $v240 + $v241 + $v242 + $v243 + $v244 + $v245 + $v246 + $v247 + $v248 + $v249;
        $sum += $v250 + $v251 + $v252 + $v253 + $v254 + $v255 + $v256 + $v257 + $v258 + $v259;
    echo "level$depth vars=", count(get_defined_vars()), " sum=$sum mid=$mid inner=$inner dyn=", $$dyn, " cow=", $cow[1], "\n";
    return $sum + $mid + $inner;
}

$total = wide_window(2, 1000);
echo "total=$total\n";
--EXPECT--
leaf vars=268 sum=5493677 dyn=22000 cow=0 shared=[21000]
level1 vars=270 sum=2893677 mid=66005 inner=5641676 dyn=12000 cow=1
level2 vars=270 sum=293677 mid=6011 inner=8601358 dyn=2000 cow=2
total=8901046
