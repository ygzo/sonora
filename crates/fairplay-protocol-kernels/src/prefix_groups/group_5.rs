#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,temari_spc_prefix_material_2638e8_state};

pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
#[inline]
unsafe fn _OSSwapInt16(mut _data: u16) -> u16 {
    return ((_data as i32) << 8 as i32
        | _data as i32 >> 8 as i32) as u16;
}
#[inline]
unsafe fn _OSSwapInt32(mut _data: u32) -> u32 {
    _data = _data.swap_bytes() as u32;
    return _data;
}
#[inline]
unsafe fn _OSSwapInt64(mut _data: u64) -> u64 {
    return _data.swap_bytes();
}
pub(crate) unsafe fn temari_spc_prefix_material_2638e8_chunk_1(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_prefix_material_2638e8_state,
) -> u32 {
    let mut v1325: u32 = ((*s).v1321 as u64)
        .wrapping_add(2685427841 as u64) as u32;
    let mut v1326: u32 = (v1325 as u64).wrapping_add((*s).v1324 as u64)
        as u32;
    let mut v1327: u32 = (v1326 as u64).wrapping_add((*s).v1319 as u64)
        as u32;
    let mut v1328: u32 = v1327 << 1 as u64;
    let mut v1329: u32 = v1328 & 4026522366u32;
    let mut v1330: u32 = v1327 ^ 2013261183u32;
    let mut v1331: u32 = ((*s).v1134 as u64)
        .wrapping_add(2500745881 as u64) as u32;
    let mut v1332: u32 = v1331.wrapping_add(v1330);
    let mut v1333: u32 = v1332.wrapping_add(v1329);
    let mut v1334: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1333 as u64
    } else {
        (v1333 as u64)
            << (16 as u64 & 31 as u64)
            | v1333 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1335: u32 = ((*s).v1211 as u64).wrapping_add(v1334 as u64)
        as u32;
    let mut v1336: u32 = v1335 << 1 as u64;
    let mut v1337: u32 = v1336 & 2662669112u32;
    let mut v1338: u32 = v1335.wrapping_sub(v1337);
    let mut v1339: u32 = v1338.wrapping_add(1331334556u32);
    let mut v1340: u32 = (v1339 as u64 ^ (*s).v1248 as u64) as u32;
    let mut v1341: u32 = v1340 ^ 1331334556u32;
    let mut v1342: u32 = v1341 << 1 as u64;
    let mut v1343: u32 = v1342 & 2662368536u32;
    let mut v1344: u32 = v1341.wrapping_add(1331184268u32);
    let mut v1345: u32 = v1344.wrapping_sub(v1343);
    let mut v1346: u32 = ((*s).v1265 as u64 ^ v1345 as u64) as u32;
    let mut v1347: u32 = v1346 ^ 2754317476u32;
    let mut v1348: u32 = (v1347 as u64).wrapping_sub((*s).v1248 as u64)
        as u32;
    let mut v1349: u32 = v1348 ^ 788526527u32;
    let mut v1350: u32 = v1348 << 1 as u64;
    let mut v1351: u32 = v1350 & 1577053054u32;
    let mut v1352: u32 = ((*s).v1120 as u64)
        .wrapping_add(1535990830 as u64) as u32;
    let mut v1353: u32 = v1352.wrapping_add(v1349);
    let mut v1354: u32 = v1353.wrapping_add(v1351);
    let mut v1355: u32 = v1354 ^ 3214929661u32;
    let mut v1356: u32 = v1354 << 1 as u64;
    let mut v1357: u32 = v1356 & 2134892026u32;
    let mut v1358: u32 = ((*s).v1210 as u64)
        .wrapping_add(3246806180 as u64) as u32;
    let mut v1359: u32 = v1358.wrapping_add(v1355);
    let mut v1360: u32 = v1359.wrapping_add(v1357);
    let mut v1361: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v1360 as u64
    } else {
        (v1360 as u64)
            << (13 as u64 & 31 as u64)
            | v1360 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1362: u32 = (v1361 as u64).wrapping_add((*s).v1248 as u64)
        as u32;
    let mut v1363: u32 = v1362 << 1 as u64;
    let mut v1364: u32 = v1363 & 3231360464u32;
    let mut v1365: u32 = v1362.wrapping_sub(v1364);
    let mut v1366: u32 = v1365.wrapping_add(1615680232u32);
    let mut v1367: u32 = v1366 ^ v1339;
    let mut v1368: u32 = ((*s).v1265 as u64 ^ (*s).v1271 as u64)
        as u32;
    let mut v1369: u32 = v1368 ^ v1367;
    let mut v1370: u32 = v1369 ^ 1833040661u32;
    let mut v1371: u32 = (*s).v112 as u32;
    let mut v1372: u32 = v1371.wrapping_add(2777375677u32);
    let mut v1373: u32 = v1372.wrapping_add(v1370);
    let mut v1374: u32 = v1373 << 1 as u64;
    let mut v1375: u32 = v1374 & 3719220950u32;
    let mut v1376: u32 = v1373 ^ 1859610475u32;
    let mut v1377: u32 = ((*s).v1248 as u64)
        .wrapping_add(1266269277 as u64) as u32;
    let mut v1378: u32 = v1377.wrapping_add(v1376);
    let mut v1379: u32 = v1378.wrapping_add(v1375);
    let mut v1380: u32 = (if 25 as u64
        & 31 as u64 == 0 as u64
    {
        v1379 as u64
    } else {
        (v1379 as u64)
            << (25 as u64 & 31 as u64)
            | v1379 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        25 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1381: u32 = (v1380 as u64).wrapping_add((*s).v1266 as u64)
        as u32;
    let mut v1382: u32 = v1381 << 1 as u64;
    let mut v1383: u32 = v1382 & 3757554174u32;
    let mut v1384: u32 = v1381 ^ 4026260735u32;
    let mut v1385: u32 = v1383.wrapping_add(v1384);
    let mut v1386: u32 = v1385.wrapping_add(268706561u32);
    let mut v1387: u32 = v1366 ^ 1615680232u32;
    let mut v1388: u32 = v1386 ^ v1387;
    let mut v1389: u32 = v1388 << 1 as u64;
    let mut v1390: u32 = v1389 & 1050974736u32;
    let mut v1391: u32 = v1388.wrapping_add(525487368u32);
    let mut v1392: u32 = v1391.wrapping_sub(v1390);
    let mut v1393: u32 = v1392 ^ 525487368u32;
    let mut v1394: u32 = v1393.wrapping_add(1u32);
    let mut v1395: u32 = v1394 << 1 as u64;
    let mut v1396: u32 = v1395 & 4277911038u32;
    let mut v1397: u32 = v1394 ^ 4286439167u32;
    let mut v1398: u32 = v1367 ^ 3504873611u32;
    let mut v1399: u32 = v1386.wrapping_add(v1398);
    let mut v1400: u32 = v1399 ^ 3094996871u32;
    let mut v1401: u32 = v1339 ^ 1331334556u32;
    let mut v1402: u32 = v1399 << 1 as u64;
    let mut v1403: u32 = v1402 & 1895026446u32;
    let mut v1404: u32 = v1401.wrapping_add(1199970425u32);
    let mut v1405: u32 = v1404.wrapping_add(v1400);
    let mut v1406: u32 = v1405.wrapping_add(v1403);
    let mut v1407: u32 = v1406 ^ 3214567247u32;
    let mut v1408: u32 = v1406 << 1 as u64;
    let mut v1409: u32 = v1408 & 2134167198u32;
    let mut v1410: u32 = ((*s).v1297 as u64)
        .wrapping_add(1080400049 as u64) as u32;
    let mut v1411: u32 = v1410.wrapping_add(v1407);
    let mut v1412: u32 = v1411.wrapping_add(v1409);
    let mut v1413: u32 = v1412 ^ 937148415u32;
    let mut v1414: u32 = v1412 << 1 as u64;
    let mut v1415: u32 = v1414 & 1874296830u32;
    let mut v1416: u32 = ((*s).v1266 as u64)
        .wrapping_add(2452581773 as u64) as u32;
    let mut v1417: u32 = v1416.wrapping_add(v1413);
    let mut v1418: u32 = v1417.wrapping_add(v1415);
    let mut v1419: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v1418 as u64
    } else {
        (v1418 as u64)
            << (12 as u64 & 31 as u64)
            | v1418 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1420: u32 = v1419.wrapping_add(v1401);
    let mut v1421: u32 = v1420 << 1 as u64;
    let mut v1422: u32 = v1421 & 1357462330u32;
    let mut v1423: u32 = v1420.wrapping_sub(v1422);
    let mut v1424: u32 = v1423.wrapping_add(678731165u32);
    let mut v1425: u32 = v1424 ^ 678731165u32;
    let mut v1426: u32 = v1397.wrapping_add(8528129u32);
    let mut v1427: u32 = v1426.wrapping_add(v1396);
    let mut v1428: u32 = v1427.wrapping_add(v1425);
    let mut v1429: u32 = v1428 ^ 3084762599u32;
    let mut v1430: u32 = v1428 << 1 as u64;
    let mut v1431: u32 = v1430 & 1874557902u32;
    let mut v1432: u32 = v1387.wrapping_add(1210204697u32);
    let mut v1433: u32 = v1432.wrapping_add(v1429);
    let mut v1434: u32 = v1433.wrapping_add(v1431);
    let mut v1435: u32 = v1434 << 1 as u64;
    let mut v1436: u32 = v1435 & 3044818158u32;
    let mut v1437: u32 = v1434 ^ 1522409079u32;
    let mut v1438: u32 = v1401.wrapping_add(2772558217u32);
    let mut v1439: u32 = v1438.wrapping_add(v1437);
    let mut v1440: u32 = v1439.wrapping_add(v1436);
    let mut v1441: u32 = v1440 << 1 as u64;
    let mut v1442: u32 = v1441 & 3883891150u32;
    let mut v1443: u32 = v1440 ^ 4089429223u32;
    let mut v1444: u32 = ((*s).v1148 as u64)
        .wrapping_add(3207403492 as u64) as u32;
    let mut v1445: u32 = v1444.wrapping_add(v1443);
    let mut v1446: u32 = v1445.wrapping_add(v1442);
    let mut v1447: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1446 as u64
    } else {
        (v1446 as u64)
            << (16 as u64 & 31 as u64)
            | v1446 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1448: u32 = v1447.wrapping_add(v1387);
    let mut v1449: u32 = v1448 << 1 as u64;
    let mut v1450: u32 = v1449 & 3756883540u32;
    let mut v1451: u32 = v1448 ^ 1878441770u32;
    let mut v1452: u32 = v1450.wrapping_add(v1451);
    let mut v1453: u32 = v1385 << 1 as u64;
    let mut v1454: u32 = v1453.wrapping_add(542208u32);
    let mut v1455: u32 = v1454 & 242226338u32;
    let mut v1456: u32 = v1385.wrapping_add(389819729u32);
    let mut v1457: u32 = v1456.wrapping_sub(v1455);
    let mut v1458: u32 = v1457 ^ v1424;
    let mut v1459: u32 = v1458 ^ 3501418547u32;
    let mut v1460: u32 = v1452.wrapping_add(2416525527u32);
    let mut v1461: u32 = v1460.wrapping_add(v1459);
    let mut v1462: u32 = v1461 << 1 as u64;
    let mut v1463: u32 = v1462 & 3211511802u32;
    let mut v1464: u32 = v1461 ^ 3753239549u32;
    let mut v1465: u32 = ((*s).v1297 as u64)
        .wrapping_add(273021186 as u64) as u32;
    let mut v1466: u32 = v1465.wrapping_sub(v1385);
    let mut v1467: u32 = v1466.wrapping_add(v1464);
    let mut v1468: u32 = v1467.wrapping_add(v1463);
    let mut v1469: u32 = v1468 ^ 196042735u32;
    let mut v1470: u32 = v1468 << 1 as u64;
    let mut v1471: u32 = v1470 & 392085470u32;
    let mut v1472: u32 = v1387.wrapping_add(1587362443u32);
    let mut v1473: u32 = v1472.wrapping_add(v1469);
    let mut v1474: u32 = v1473.wrapping_add(v1471);
    let mut v1475: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v1474 as u64
    } else {
        (v1474 as u64)
            << (13 as u64 & 31 as u64)
            | v1474 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1476: u32 = v1475.wrapping_add(v1385);
    let mut v1477: u32 = v1476.wrapping_add(1257838027u32);
    let mut v1478: u32 = v1476.wrapping_add(268706560u32);
    let mut v1479: u32 = v1452.wrapping_add(2416525526u32);
    let mut v1480: u32 = v1479 ^ v1425;
    let mut v1481: u32 = v1480 << 1 as u64;
    let mut v1482: u32 = v1481 & 1819693252u32;
    let mut v1483: u32 = v1480.wrapping_add(909846626u32);
    let mut v1484: u32 = v1483.wrapping_sub(v1482);
    let mut v1485: u32 = v1484 ^ 909846626u32;
    let mut v1486: u32 = v1485.wrapping_add(1u32);
    let mut v1487: u32 = v1486 << 1 as u64;
    let mut v1488: u32 = v1487 & 4284476814u32;
    let mut v1489: u32 = v1486 ^ 2142238407u32;
    let mut v1490: u32 = v1488.wrapping_add(v1489);
    let mut v1491: u32 = v1490.wrapping_add(v1477);
    let mut v1492: u32 = v1491 << 1 as u64;
    let mut v1493: u32 = v1492.wrapping_add(2327194846u32);
    let mut v1494: u32 = v1493 & 3638559638u32;
    let mut v1495: u32 = v1491.wrapping_add(2982877242u32);
    let mut v1496: u32 = v1495.wrapping_sub(v1494);
    let mut v1497: u32 = v1424 ^ v1496;
    let mut v1498: u32 = v1497 ^ 1141152854u32;
    let mut v1499: u32 = (*s).v113 as u32;
    let mut v1500: u32 = v1498.wrapping_add(v1499);
    let mut v1501: u32 = v1500 << 1 as u64;
    let mut v1502: u32 = v1501 & 2914778058u32;
    let mut v1503: u32 = v1500 ^ 1457389029u32;
    let mut v1504: u32 = v1385.wrapping_add(4057391255u32);
    let mut v1505: u32 = v1504.wrapping_add(v1503);
    let mut v1506: u32 = v1505.wrapping_add(v1502);
    let mut v1507: u32 = (if 25 as u64
        & 31 as u64 == 0 as u64
    {
        v1506 as u64
    } else {
        (v1506 as u64)
            << (25 as u64 & 31 as u64)
            | v1506 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        25 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1508: u32 = v1507.wrapping_add(v1425);
    let mut v1509: u32 = v1508 << 1 as u64;
    let mut v1510: u32 = v1509 & 3779058670u32;
    let mut v1511: u32 = v1508 ^ 4037012983u32;
    let mut v1512: u32 = v1510.wrapping_add(v1511);
    let mut v1513: u32 = v1512.wrapping_add(257954313u32);
    let mut v1514: u32 = v1513 & v1478;
    let mut v1515: u32 = v1514 << 1 as u64;
    let mut v1516: u32 = v1515 & 4292308468u32;
    let mut v1517: u32 = v1514 ^ 4293637882u32;
    let mut v1518: u32 = v1476.wrapping_add(268706561u32);
    let mut v1519: u32 = v1518 & v1460;
    let mut v1520: u32 = v1519 ^ 371397647u32;
    let mut v1521: u32 = v1519 << 1 as u64;
    let mut v1522: u32 = v1521 & 3552172000u32;
    let mut v1523: u32 = v1520.wrapping_sub(v1522);
    let mut v1524: u32 = v1512.wrapping_add(v1523);
    let mut v1525: u32 = v1524 << 1 as u64;
    let mut v1526: u32 = v1525.wrapping_add(4068080628u32);
    let mut v1527: u32 = v1526 & 3766316280u32;
    let mut v1528: u32 = v1524.wrapping_add(1769714806u32);
    let mut v1529: u32 = v1528.wrapping_sub(v1527);
    let mut v1530: u32 = v1479 ^ v1529;
    let mut v1531: u32 = v1530 ^ 1883158140u32;
    let mut v1532: u32 = v1531 << 1 as u64;
    let mut v1533: u32 = v1532 & 1360339552u32;
    let mut v1534: u32 = v1531.wrapping_add(680169776u32);
    let mut v1535: u32 = v1534.wrapping_sub(v1533);
    let mut v1536: u32 = v1535 ^ 680169776u32;
    let mut v1537: u64 = (*s).v116 ^ (*s).v115;
    let mut v1538: u32 = v1537 as u32;
    let mut v1539: u32 = v1538 ^ 3542916872u32;
    let mut v1540: u32 = v1536.wrapping_add(v1539);
    let mut v1541: u32 = v1540 << 1 as u64;
    let mut v1542: u32 = v1541 & 4259215228u32;
    let mut v1543: u32 = v1540 ^ 4277091262u32;
    let mut v1544: u32 = v1425.wrapping_add(2328475770u32);
    let mut v1545: u32 = v1544.wrapping_add(v1543);
    let mut v1546: u32 = v1545.wrapping_add(v1542);
    let mut v1547: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v1546 as u64
    } else {
        (v1546 as u64)
            << (12 as u64 & 31 as u64)
            | v1546 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1548: u32 = v1479.wrapping_add(v1547);
    let mut v1549: u32 = v1548 << 1 as u64;
    let mut v1550: u32 = v1549 & 1343996576u32;
    let mut v1551: u32 = v1548.wrapping_sub(v1550);
    let mut v1552: u32 = v1551.wrapping_add(671998288u32);
    let mut v1553: u32 = v1552 ^ 671998288u32;
    let mut v1554: u32 = v1517.wrapping_add(1329414u32);
    let mut v1555: u32 = v1554.wrapping_add(v1516);
    let mut v1556: u32 = v1555.wrapping_add(v1553);
    let mut v1557: u32 = v1556 ^ 3124690835u32;
    let mut v1558: u32 = v1556 << 1 as u64;
    let mut v1559: u32 = v1558 & 1954414374u32;
    let mut v1560: u32 = ((*s).v125 as u64)
        .wrapping_add(1442815998 as u64) as u32;
    let mut v1561: u32 = (v1560 as u64).wrapping_add((*s).v126 as u64)
        as u32;
    let mut v1562: u32 = (v1561 as u64).wrapping_add((*s).v127 as u64)
        as u32;
    let mut v1563: u32 = (v1562 as u64).wrapping_add((*s).v128 as u64)
        as u32;
    let mut v1564: u32 = v1563.wrapping_add(v1452);
    let mut v1565: u32 = v1564.wrapping_add(v1477);
    let mut v1566: u32 = v1565.wrapping_add(v1557);
    let mut v1567: u32 = v1566.wrapping_add(v1559);
    let mut v1568: u32 = v1567 << 1 as u64;
    let mut v1569: u32 = v1568.wrapping_add(2117851160u32);
    let mut v1570: u32 = v1569 & 1112231274u32;
    let mut v1571: u32 = v1567.wrapping_sub(v1570);
    let mut v1572: u32 = v1512 << 1 as u64;
    let mut v1573: u32 = v1572.wrapping_add(515908624u32);
    let mut v1574: u32 = v1573 & 1106968624u32;
    let mut v1575: u32 = v1512.wrapping_add(811438624u32);
    let mut v1576: u32 = v1575.wrapping_sub(v1574);
    let mut v1577: u32 = v1552 ^ v1576;
    let mut v1578: u32 = v1577 ^ 149971272u32;
    let mut v1579: u64 = v1578 as u64;
    let mut v1580: u64 = v1577 as u64;
    let mut v1581: u64 = v1580 << 32 as u64;
    let mut v1582: u64 = v1581 | v1579;
    let mut v1583: u64 = v1582 >> 2 as u64;
    let mut v1584: u32 = v1583 as u32;
    let mut v1585: u32 = v1571.wrapping_add(541299393u32);
    let mut v1586: u32 = v1585 << 16 as u64;
    let mut v1587: u32 = v1586 & 196608u32;
    let mut v1588: u32 = v1587 ^ 196608u32;
    let mut v1589: u32 = v1588 << 1 as u64;
    let mut v1590: u32 = v1589 & 131072u32;
    let mut v1591: u32 = v1588.wrapping_add(602511391u32);
    let mut v1592: u32 = v1591.wrapping_sub(v1590);
    let mut v1593: u32 = v1592 ^ 61446991u32;
    let mut v1594: u32 = v1593 << 1 as u64;
    let mut v1595: u32 = v1594 & 10224288u32;
    let mut v1596: u32 = v1593.wrapping_add(1204727288u32);
    let mut v1597: u32 = v1596.wrapping_sub(v1595);
    let mut v1598: u32 = v1586 ^ 2796879872u32;
    let mut v1599: u32 = v1598 << 1 as u64;
    let mut v1600: u32 = v1599 & 1108213760u32;
    let mut v1601: u32 = v1598.wrapping_add(554116324u32);
    let mut v1602: u32 = v1601.wrapping_sub(v1600);
    let mut v1603: u32 = v1602 & 4294705152u32;
    let mut v1604: u32 = v1603 ^ 2825912320u32;
    let mut v1605: u32 = v1604 << 1 as u64;
    let mut v1606: u32 = v1605 & 4282908672u32;
    let mut v1607: u32 = v1604.wrapping_add(4288979860u32);
    let mut v1608: u32 = v1607.wrapping_sub(v1606);
    let mut v1609: u32 = v1608 ^ 2145755420u32;
    let mut v1610: u32 = v1609 << 1 as u64;
    let mut v1611: u32 = v1610 & 2523922432u32;
    let mut v1612: u32 = v1609.wrapping_add(1262014834u32);
    let mut v1613: u32 = v1612.wrapping_sub(v1611);
    let mut v1614: u32 = v1597 ^ 1737273000u32;
    let mut v1615: u32 = v1613 ^ 1108202490u32;
    let mut v1616: u32 = v1615 | v1614;
    let mut v1617: u32 = v1616 << 1 as u64;
    let mut v1618: u32 = v1617 & 3602618952u32;
    let mut v1619: u32 = v1616.wrapping_add(1801309476u32);
    let mut v1620: u32 = v1619.wrapping_sub(v1618);
    let mut v1621: u32 = (v1585 as u64 >> 16 as u64)
        as u32;
    let mut v1622: u32 = v1620 ^ 1801309476u32;
    let mut v1623: u32 = v1621 ^ 8485u32;
    let mut v1624: u32 = v1622 | v1623;
    let mut v1625: u32 = v1624 ^ 4227790799u32;
    let mut v1626: u32 = (if 2 as u64
        & 31 as u64 == 0 as u64
    {
        v1584 as u64
    } else {
        (v1584 as u64)
            << (2 as u64 & 31 as u64)
            | v1584 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        2 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1627: u32 = v1625.wrapping_add(v1476);
    let mut v1628: u32 = v1624 << 1 as u64;
    let mut v1629: u32 = v1628 & 4160614302u32;
    let mut v1630: u32 = v1629.wrapping_add(v1627);
    let mut v1631: u32 = v1630.wrapping_add(2576683850u32);
    let mut v1632: u64 = v1631 as u64;
    let mut v1633: u32 = v1630.wrapping_add(335883058u32);
    let mut v1634: u32 = v1552 ^ 3622969007u32;
    let mut v1635: u32 = v1633 & v1634;
    let mut v1636: u32 = v1635 ^ 3754382333u32;
    let mut v1637: u32 = v1635 << 1 as u64;
    let mut v1638: u32 = v1637 & 3213797370u32;
    let mut v1639: u32 = v1638.wrapping_add(v1636);
    let mut v1640: u32 = v1371.wrapping_add(701333422u32);
    let mut v1641: u32 = v1640.wrapping_add(v1476);
    let mut v1642: u32 = v1641.wrapping_add(v1512);
    let mut v1643: u32 = v1642.wrapping_sub(v1626);
    let mut v1644: u32 = v1643.wrapping_add(v1630);
    let mut v1645: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v1644 as u64
    } else {
        (v1644 as u64)
            << (13 as u64 & 31 as u64)
            | v1644 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1646: u32 = v1645.wrapping_add(v1512);
    let mut v1647: u32 = v1646.wrapping_add(1250316303u32);
    let mut v1648: u32 = v1639.wrapping_add(v1647);
    let mut v1649: u32 = v1648 << 1 as u64;
    let mut v1650: u32 = v1649.wrapping_add(35970042u32);
    let mut v1651: u32 = v1650 & 95642716u32;
    let mut v1652: u32 = v1648.wrapping_add(3891011627u32);
    let mut v1653: u32 = v1652.wrapping_sub(v1651);
    let mut v1654: u32 = v1552 ^ v1653;
    let mut v1655: u32 = v1654 ^ 718558078u32;
    let mut v1656: u64 = prefix_read_sized::<8>(ctx, (*s).v57);
    let mut v1657: u32 = v1656 as u32;
    let mut v1658: u32 = v1657.wrapping_add(5543945u32);
    let mut v1659: u32 = v1658.wrapping_add(v1655);
    let mut v1660: u32 = v1659 ^ 133158822u32;
    let mut v1661: u32 = v1659 << 1 as u64;
    let mut v1662: u32 = v1661 & 266317644u32;
    let mut v1663: u32 = v1512.wrapping_add(167141901u32);
    let mut v1664: u32 = v1663.wrapping_add(v1660);
    let mut v1665: u32 = v1664.wrapping_add(v1662);
    let mut v1666: u32 = v1631 << 1 as u64;
    let mut v1667: u32 = 186634286u32.wrapping_sub(v1666);
    let mut v1668: u32 = v1667 & 2966163088u32;
    let mut v1669: u32 = v1630.wrapping_add(v1668);
    let mut v1670: u32 = 1147198485u32.wrapping_sub(v1669);
    let mut v1671: u32 = v1670 & 4294967294u32;
    let mut v1672: u32 = v1671 ^ 994641070u32;
    let mut v1673: u32 = v1672 << 1 as u64;
    let mut v1674: u32 = v1673 & 99472176u32;
    let mut v1675: u32 = v1672.wrapping_add(49736088u32);
    let mut v1676: u32 = v1675.wrapping_sub(v1674);
    let mut v1677: u32 = v1676 ^ 31451966u32;
    let mut v1678: u32 = v1677 << 1 as u64;
    let mut v1679: u32 = v1678 & 166719744u32;
    let mut v1680: u32 = v1677.wrapping_add(83359872u32);
    let mut v1681: u32 = v1680.wrapping_sub(v1679);
    let mut v1682: u32 = v1646.wrapping_add(257954313u32);
    let mut v1683: u32 = v1627 & 1u32;
    let mut v1684: u32 = v1683 ^ 1u32;
    let mut v1685: u32 = v1682.wrapping_add(v1684);
    let mut v1686: u32 = v1685 << 1 as u64;
    let mut v1687: u32 = v1686 & 1261683322u32;
    let mut v1688: u32 = v1647 & v1684;
    let mut v1689: u32 = v1682.wrapping_sub(v1684);
    let mut v1690: u32 = v1689 << 1 as u64;
    let mut v1691: u32 = v1690 & 2724201674u32;
    let mut v1692: u32 = v1689.wrapping_sub(v1691);
    let mut v1693: u32 = v1692.wrapping_add(1362100837u32);
    let mut v1694: u32 = v1685.wrapping_add(630841661u32);
    let mut v1695: u32 = v1694.wrapping_sub(v1687);
    let mut v1696: u32 = v1695 ^ v1693;
    let mut v1697: u32 = v1696 ^ 1957290840u32;
    let mut v1698: u8 = ((v1688 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1699: u32 = (if v1698 as i32 != 0 {
        v1697 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v1700: u32 = v1699 << 1 as u64;
    let mut v1701: u32 = v1700 & 1960387318u32;
    let mut v1702: u32 = v1699.wrapping_add(980193659u32);
    let mut v1703: u32 = v1702.wrapping_sub(v1701);
    let mut v1704: u32 = (if 25 as u64
        & 31 as u64 == 0 as u64
    {
        v1665 as u64
    } else {
        (v1665 as u64)
            << (25 as u64 & 31 as u64)
            | v1665 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        25 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1705: u32 = v1704.wrapping_add(v1553);
    let mut v1706: u32 = v1705 ^ 2122314614u32;
    let mut v1707: u32 = v1705 << 1 as u64;
    let mut v1708: u32 = v1707 & 4244629228u32;
    let mut v1709: u32 = v1708.wrapping_add(v1706);
    let mut v1710: u64 = v1709 as u64;
    let mut v1711: u32 = v1681 ^ v1703;
    let mut v1712: u32 = v1711 ^ v1693;
    let mut v1713: u32 = v1712 ^ 4031943969u32;
    let mut v1714: u32 = v1713.wrapping_add(2172652683u32);
    let mut v1715: u32 = v1714.wrapping_add(v1709);
    let mut v1716: u64 = prefix_read_sized::<4>(ctx, (*s).v55);
    let mut v1717: u32 = v1716 as u32;
    let mut v1718: u32 = v1553.wrapping_add(v1717);
    let mut v1719: u32 = v1715 ^ 2103508207u32;
    let mut v1720: u32 = v1718.wrapping_add(v1631);
    let mut v1721: u32 = v1720.wrapping_add(v1719);
    let mut v1722: u64 = v1721 as u64;
    let mut v1723: u32 = v1721.wrapping_add(4214537981u32);
    let mut v1724: u32 = v1715 << 1 as u64;
    let mut v1725: u32 = v1724 & 4207016414u32;
    let mut v1726: u32 = v1723.wrapping_add(v1725);
    let mut v1727: u32 = v1647 << 1 as u64;
    let mut v1728: u32 = v1727.wrapping_add(2310243314u32);
    let mut v1729: u32 = v1728 & 4068772874u32;
    let mut v1730: u32 = v1646.wrapping_add(2292340749u32);
    let mut v1731: u32 = v1730.wrapping_sub(v1729);
    let mut v1732: u32 = v1709.wrapping_add(2172652682u32);
    let mut v1733: u32 = v1731 ^ v1732;
    let mut v1734: u32 = v1733 ^ 2034386437u32;
    let mut v1735: u32 = v1734 << 1 as u64;
    let mut v1736: u32 = v1735 & 42767708u32;
    let mut v1737: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v1726 as u64
    } else {
        (v1726 as u64)
            << (12 as u64 & 31 as u64)
            | v1726 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1738: u32 = v1734.wrapping_add(21383854u32);
    let mut v1739: u32 = v1738.wrapping_sub(v1736);
    let mut v1740: u32 = v1630.wrapping_add(666029985u32);
    let mut v1741: u32 = v1740.wrapping_add(v1737);
    let mut v1742: u64 = v1741 as u64;
    let mut v1743: u32 = v1739 ^ 4273583441u32;
    let mut v1744: u32 = v1743.wrapping_add(3964820370u32);
    let mut v1745: u32 = v1744.wrapping_add(v1741);
    let mut v1746: u32 = v1745 ^ 3185508351u32;
    let mut v1747: u32 = v1745 << 1 as u64;
    let mut v1748: u32 = v1747 & 2076049406u32;
    let mut v1749: u32 = v1371.wrapping_add(1817805143u32);
    let mut v1750: u32 = v1749.wrapping_add(v1630);
    let mut v1751: u32 = v1750.wrapping_sub(v1646);
    let mut v1752: u32 = v1751.wrapping_add(3044650993u32);
    let mut v1753: u32 = v1752.wrapping_add(v1746);
    let mut v1754: u32 = v1753.wrapping_add(v1748);
    let mut v1755: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1754 as u64
    } else {
        (v1754 as u64)
            << (16 as u64 & 31 as u64)
            | v1754 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1756: u32 = v1755.wrapping_add(v1646);
    let mut v1757: u32 = v1756.wrapping_add(257954313u32);
    let mut v1758: u64 = v1757 as u64;
    let mut v1759: u32 = v1737.wrapping_add(v1630);
    let mut v1760: u32 = v1759.wrapping_add(335883058u32);
    let mut v1761: u32 = v1757 ^ v1760;
    let mut v1762: u32 = v1761 << 1 as u64;
    let mut v1763: u32 = v1762 & 1260790846u32;
    let mut v1764: u32 = v1761.wrapping_add(630395423u32);
    let mut v1765: u32 = v1764.wrapping_sub(v1763);
    let mut v1766: u32 = v1756.wrapping_add(6296073u32);
    let mut v1767: u32 = v1766 & 4194304u32;
    let mut v1768: u32 = v1767 ^ 4194301290u32;
    let mut v1769: u32 = v1765 ^ 3664571872u32;
    let mut v1770: u64 = prefix_read_sized::<8>(ctx, (*s).v80);
    let mut v1771: u32 = v1770 as u32;
    let mut v1772: u32 = v1771.wrapping_add(1226417901u32);
    let mut v1773: u32 = v1772.wrapping_add(v1769);
    let mut v1774: u32 = v1767 << 1 as u64;
    let mut v1775: u32 = v1768.wrapping_add(v1774);
    let mut v1776: u64 = v1775 as u64;
    let mut v1777: u32 = v1775.wrapping_add(100666006u32);
    let mut v1778: u32 = v1759.wrapping_add(335883057u32);
    let mut v1779: u32 = v1756.wrapping_add(322715664u32);
    let mut v1780: u64 = v1779 as u64;
    let mut v1781: u32 = v1777 & v1778;
    let mut v1782: u32 = v1781 << 1 as u64;
    let mut v1783: u32 = v1782 & 1929379840u32;
    let mut v1784: u32 = v1773 ^ 4236238655u32;
    let mut v1785: u32 = v1773 << 1 as u64;
    let mut v1786: u32 = v1785 & 4177510014u32;
    let mut v1787: u32 = v1646.wrapping_add(1345932089u32);
    let mut v1788: u32 = v1787.wrapping_add(v1784);
    let mut v1789: u32 = v1788.wrapping_add(v1786);
    let mut v1790: u64 = v1789 as u64;
    let mut v1791: u8 = ((v1781 == v1783) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v1792: u8 = ((v1791 ^ 1u8)
        as u64 & 1 as u64) as u8;
    let mut v1793: u64 = v1791 as u64;
    let mut v1794: u64 = (if v1791 as i32 != 0 {
        82 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1795: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551312 as u64);
    let mut v1796: u64 = prefix_read_sized::<4>(ctx, v1795);
    let mut v1797: u64 = v1796.wrapping_add(v1793);
    let mut v1798: u64 = -(v1792 as i32) as u64;
    let mut v1799: u64 = v1796.wrapping_add(v1798);
    let mut v1800: u64 = v1799.wrapping_add(v1794);
    let mut v1801: u64 = v1800 & (4294967295 as u64);
    let mut v1802: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551368 as u64);
    let mut v1803: u64 = prefix_read_sized::<8>(ctx, v1802);
    let mut v1804: u64 = v1803 << 1 as u64;
    let mut v1805: u64 = v1804 & (4294967294 as u64);
    let mut v1806: u64 = v1797 << 32 as u64;
    let mut v1807: u64 = (*s)
        .p1
        .wrapping_add(29520 as u64);
    let mut v1808: u64 = (v1806 as i64 >> 30 as u64)
        as u64;
    let mut v1809: u64 = v1808.wrapping_add(v1807);
    let mut v1810: u64 = prefix_read_sized::<4>(ctx, v1809);
    let mut v1811: u64 = v1810 << 32 as u64;
    let mut v1812: u64 = (v1811 as i64 >> 32 as u64)
        as u64;
    let mut v1813: u64 = (*s)
        .p1
        .wrapping_add(2504936 as u64);
    let mut v1814: u64 = v1812.wrapping_add(v1813);
    let mut v1815: u8 = ((v1814 < v1812) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v1816: u64 = (18446744073707046679 as u64)
        .wrapping_sub((*s).p1);
    let mut v1817: u64 = v1816 ^ v1812;
    let mut v1818: u64 = v1814 ^ v1812;
    let mut v1819: u64 = v1818 & v1817;
    let mut v1820: u8 = ((v1814 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1821: u8 = v1814 as u8;
    let mut v1822: u8 = (v1821 as u64 >> 4 as u64)
        as u8;
    let mut v1823: u8 = v1822 ^ v1821;
    let mut v1824: u8 = (v1823 as u64 >> 2 as u64)
        as u8;
    let mut v1825: u8 = v1824 ^ v1823;
    let mut v1826: u8 = (v1825 as u64 >> 1 as u64)
        as u8;
    let mut v1827: u8 = v1826 ^ v1825;
    *(*s).p0 = v1814;
    *(*s).v0 = v1807;
    *(*s).v1 = v1776;
    *(*s).v3 = v1790;
    *(*s).v5 = v1813;
    *(*s).v6 = v1801;
    *(*s).v7 = (*s).v8;
    *(*s).v9 = (*s).v10;
    *(*s).v11 = v1632;
    *(*s).v13 = (*s).v112;
    *(*s).v15 = v1710;
    *(*s).v16 = v1758;
    *(*s).v18 = v1805;
    *(*s).v19 = v1722;
    *(*s).v21 = v1780;
    *(*s).v22 = v1742;
    let mut v1844: u8 = v1827 << 2 as u64;
    let mut v1845: u8 = v1844 & 4u8;
    let mut v1846: u8 = v1815;
    let mut v1847: u8 = v1845 | v1846;
    let mut v1848: u8 = v1847 ^ 4u8;
    let mut v1849: u64 = v1848 as u64;
    let mut v1850: u64 = (if v1820 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1851: u64 = v1814 >> 56 as u64;
    let mut v1852: u64 = v1851 & (128 as u64);
    let mut v1853: u64 = v1819 >> 52 as u64;
    let mut v1854: u64 = v1853 & (2048 as u64);
    let mut v1855: u64 = v1852 | v1850;
    let mut v1856: u64 = v1855 | v1854;
    let mut v1857: u64 = v1856 | v1849;
    *(*s).v24 = v1857;
    *(*s).v25 = 2245 as u64;
    let mut v1860: u64 = v1814.wrapping_sub((*s).p1);
    (*s).result = v1860;
    return 0xffffffff as u32;
}
