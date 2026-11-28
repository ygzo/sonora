#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_key_setup_2e0ac7_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2e0ac7_chunk_1(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_key_setup_2e0ac7_state,
) -> u32 {
    let mut v1384: u32 = (((*s).v1383 as u64) << 1 as u64)
        as u32;
    let mut v1385: u32 = v1384 & 2487035904u32;
    let mut v1386: u32 = ((*s).v1383 as u64)
        .wrapping_add(1243518050 as u64) as u32;
    let mut v1387: u32 = v1386.wrapping_sub(v1385);
    let mut v1388: u64 = (*s)
        .v793
        .wrapping_add(5045 as u64);
    let mut v1389: u64 = prefix_read_sized::<1>(ctx, v1388);
    let mut v1390: u32 = v1389 as u32;
    let mut v1391: u32 = v1390 & 255u32;
    let mut v1392: u32 = v1391 ^ 50u32;
    let mut v1393: u32 = v1392 << 1 as u64;
    let mut v1394: u32 = v1393 & 240u32;
    let mut v1395: u32 = v1392.wrapping_add(1784684152u32);
    let mut v1396: u32 = v1395.wrapping_sub(v1394);
    let mut v1397: u32 = v1387 ^ 1243518050u32;
    let mut v1398: u32 = v1396 ^ 1784684152u32;
    let mut v1399: u32 = v1397 | v1398;
    let mut v1400: u64 = v1399 as u64;
    let mut v1401: u64 = (*s)
        .v793
        .wrapping_add(2936 as u64);
    let mut v1402: u64 = prefix_read_sized::<1>(ctx, v1401);
    let mut v1403: u32 = v1402 as u32;
    let mut v1404: u32 = v1403 & 255u32;
    let mut v1405: u32 = v1404 ^ 50u32;
    let mut v1406: u32 = v1405 << 1 as u64;
    let mut v1407: u32 = v1406 & 174u32;
    let mut v1408: u32 = v1405.wrapping_add(1447723351u32);
    let mut v1409: u32 = v1408.wrapping_sub(v1407);
    let mut v1410: u64 = (*s)
        .v803
        .wrapping_add(5280 as u64);
    let mut v1411: u64 = prefix_read_sized::<1>(ctx, v1410);
    let mut v1412: u32 = v1411 as u32;
    let mut v1413: u32 = v1412 & 255u32;
    let mut v1414: u32 = v1413 ^ 50u32;
    let mut v1415: u32 = v1414 << 1 as u64;
    let mut v1416: u32 = v1415 & 352u32;
    let mut v1417: u32 = v1414.wrapping_sub(v1416);
    let mut v1418: u32 = (((*s).v1241 as u64)
        << 16 as u64) as u32;
    let mut v1419: u32 = v1418 ^ 625016832u32;
    let mut v1420: u32 = v1419 & 132775936u32;
    let mut v1421: u32 = v1418 & 42467328u32;
    let mut v1422: u32 = v1420 ^ v1421;
    let mut v1423: u32 = v1419.wrapping_add(2103574875u32);
    let mut v1424: u32 = v1422 << 1 as u64;
    let mut v1425: u32 = v1423.wrapping_sub(v1424);
    let mut v1426: u32 = v1417 << 8 as u64;
    let mut v1427: u32 = v1426.wrapping_add(681619456u32);
    let mut v1428: u32 = v1427 ^ 681619456u32;
    let mut v1429: u32 = v1428 << 1 as u64;
    let mut v1430: u32 = v1429 & 248617984u32;
    let mut v1431: u32 = v1428.wrapping_add(1198050972u32);
    let mut v1432: u32 = v1431.wrapping_sub(v1430);
    let mut v1433: u32 = v1425 ^ 2103574875u32;
    let mut v1434: u32 = v1432 ^ 1198050972u32;
    let mut v1435: u32 = v1434 | v1433;
    let mut v1436: u32 = v1435 << 1 as u64;
    let mut v1437: u32 = v1436 & 3321877126u32;
    let mut v1438: u32 = v1435.wrapping_add(1660938563u32);
    let mut v1439: u32 = v1438.wrapping_sub(v1437);
    let mut v1440: u32 = v1439 ^ 1660938563u32;
    let mut v1441: u32 = v1409 ^ 1447723351u32;
    let mut v1442: u32 = v1440 | v1441;
    let mut v1443: u32 = v1442 << 1 as u64;
    let mut v1444: u32 = v1443 & 14691606u32;
    let mut v1445: u32 = v1442.wrapping_sub(v1444);
    let mut v1446: u32 = v1445 << 8 as u64;
    let mut v1447: u32 = v1446.wrapping_add(1880525568u32);
    let mut v1448: u32 = v1447 ^ 1880525568u32;
    let mut v1449: u32 = v1448 << 1 as u64;
    let mut v1450: u32 = v1449 & 2140027904u32;
    let mut v1451: u32 = v1448.wrapping_add(1070014126u32);
    let mut v1452: u32 = v1451.wrapping_sub(v1450);
    let mut v1453: u64 = (*s)
        .v1336
        .wrapping_add(1108 as u64);
    let mut v1454: u64 = prefix_read_sized::<1>(ctx, v1453);
    let mut v1455: u64 = v1454 & (255 as u64);
    let mut v1456: u64 = v1455 ^ (50 as u64);
    let mut v1457: u64 = v1456 << 1 as u64;
    let mut v1458: u64 = v1457 & (82 as u64);
    let mut v1459: u64 = v1456.wrapping_sub(v1458);
    let mut v1460: u32 = v1459 as u32;
    let mut v1461: u32 = v1460.wrapping_add(2026881065u32);
    let mut v1462: u32 = v1452 ^ 1070014126u32;
    let mut v1463: u32 = v1461 ^ 2026881065u32;
    let mut v1464: u32 = v1462 | v1463;
    let mut v1465: u64 = v1464 as u64;
    let mut v1466: u64 = (*s)
        .v793
        .wrapping_add(706 as u64);
    let mut v1467: u64 = prefix_read_sized::<1>(ctx, v1466);
    let mut v1468: u32 = v1467 as u32;
    let mut v1469: u32 = v1468 & 255u32;
    let mut v1470: u32 = v1469 ^ 50u32;
    let mut v1471: u32 = v1470 << 1 as u64;
    let mut v1472: u32 = v1471 & 22u32;
    let mut v1473: u32 = v1470.wrapping_sub(v1472);
    let mut v1474: u64 = prefix_read_sized::<8>(ctx, (*s).v643);
    let mut v1475: u64 = v1474
        .wrapping_add(5174 as u64);
    let mut v1476: u64 = prefix_read_sized::<1>(ctx, v1475);
    let mut v1477: u32 = v1473 << 16 as u64;
    let mut v1478: u32 = v1477.wrapping_add(453705728u32);
    let mut v1479: u32 = v1478 ^ 453705728u32;
    let mut v1480: u32 = v1479 << 1 as u64;
    let mut v1481: u32 = v1480 & 443154432u32;
    let mut v1482: u32 = v1479.wrapping_add(1295357367u32);
    let mut v1483: u32 = v1482.wrapping_sub(v1481);
    let mut v1484: u32 = v1476 as u32;
    let mut v1485: u32 = v1484 << 8 as u64;
    let mut v1486: u32 = v1485 & 65280u32;
    let mut v1487: u32 = v1486 ^ 4294954240u32;
    let mut v1488: u32 = v1487.wrapping_add(2479751168u32);
    let mut v1489: u32 = v1488 ^ 2479750912u32;
    let mut v1490: u32 = v1489 << 1 as u64;
    let mut v1491: u32 = v1490 & 111616u32;
    let mut v1492: u32 = v1489.wrapping_add(1170594469u32);
    let mut v1493: u32 = v1492.wrapping_sub(v1491);
    let mut v1494: u32 = v1483 ^ 1295357367u32;
    let mut v1495: u32 = v1493 ^ 1170594469u32;
    let mut v1496: u32 = v1494 | v1495;
    let mut v1497: u32 = v1496 << 1 as u64;
    let mut v1498: u32 = v1497 & 427264514u32;
    let mut v1499: u32 = v1496.wrapping_add(213632257u32);
    let mut v1500: u32 = v1499.wrapping_sub(v1498);
    let mut v1501: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551416 as u64);
    let mut v1502: u64 = prefix_read_sized::<8>(ctx, v1501);
    let mut v1503: u64 = v1502
        .wrapping_add(4529 as u64);
    let mut v1504: u64 = prefix_read_sized::<1>(ctx, v1503);
    let mut v1505: u32 = v1504 as u32;
    let mut v1506: u32 = v1505 & 255u32;
    let mut v1507: u32 = v1506 ^ 50u32;
    let mut v1508: u32 = v1507 << 1 as u64;
    let mut v1509: u32 = v1508 & 466u32;
    let mut v1510: u32 = v1507.wrapping_add(670023401u32);
    let mut v1511: u32 = v1510.wrapping_sub(v1509);
    let mut v1512: u32 = v1500 ^ 213632257u32;
    let mut v1513: u32 = v1511 ^ 670023401u32;
    let mut v1514: u32 = v1512 | v1513;
    let mut v1515: u32 = v1514 << 1 as u64;
    let mut v1516: u32 = v1515 & 14374772u32;
    let mut v1517: u32 = v1514.wrapping_sub(v1516);
    let mut v1518: u32 = v1517 << 8 as u64;
    let mut v1519: u32 = v1518.wrapping_add(3987454464u32);
    let mut v1520: u32 = v1519 ^ 3987454464u32;
    let mut v1521: u32 = v1520 << 1 as u64;
    let mut v1522: u32 = v1521 & 3497751552u32;
    let mut v1523: u32 = v1520.wrapping_add(1748875936u32);
    let mut v1524: u32 = v1523.wrapping_sub(v1522);
    let mut v1525: u64 = (*s)
        .v1336
        .wrapping_add(2587 as u64);
    let mut v1526: u64 = prefix_read_sized::<1>(ctx, v1525);
    let mut v1527: u32 = v1526 as u32;
    let mut v1528: u32 = v1527 & 255u32;
    let mut v1529: u32 = v1528 ^ 50u32;
    let mut v1530: u32 = v1529 << 1 as u64;
    let mut v1531: u32 = v1530 & 346u32;
    let mut v1532: u32 = v1529.wrapping_add(1339594925u32);
    let mut v1533: u32 = v1532.wrapping_sub(v1531);
    let mut v1534: u32 = v1524 ^ 1748875936u32;
    let mut v1535: u32 = v1533 ^ 1339594925u32;
    let mut v1536: u32 = v1534 | v1535;
    let mut v1537: u64 = v1536 as u64;
    let mut v1538: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551352 as u64);
    let mut v1539: u64 = prefix_read_sized::<8>(ctx, v1538);
    let mut v1540: u64 = v1539 << 32 as u64;
    let mut v1541: u64 = (*s)
        .p1
        .wrapping_add(29520 as u64);
    let mut v1542: u64 = (v1540 as i64 >> 30 as u64)
        as u64;
    let mut v1543: u64 = v1542.wrapping_add(v1541);
    let mut v1544: u64 = prefix_read_sized::<4>(ctx, v1543);
    let mut v1545: u64 = v1544 << 32 as u64;
    let mut v1546: u64 = (v1545 as i64 >> 32 as u64)
        as u64;
    let mut v1547: u64 = (*s)
        .p1
        .wrapping_add(3017415 as u64);
    let mut v1548: u64 = v1547.wrapping_add(v1546);
    let mut v1549: u64 = v1539
        .wrapping_add(4294967293 as u64);
    let mut v1550: u64 = v1549 & (4294967295 as u64);
    let mut v1551: u32 = (((*s).v1232 as u64)
        << 11 as u64) as u32;
    let mut v1552: u32 = v1551.wrapping_add(3419879424u32);
    let mut v1553: u32 = v1552 ^ 3419879424u32;
    let mut v1554: u64 = v1553 as u64;
    let mut v1555: u64 = (*s).v1186 >> 5 as u64;
    let mut v1556: u64 = (*s)
        .v5
        .wrapping_add(18446744073709545280 as u64);
    prefix_write_sized::<4>(ctx, v1556, v1555);
    let mut v1558: u64 = prefix_read_sized::<8>(ctx, (*s).v142);
    let mut v1559: u32 = v1558 as u32;
    let mut v1560: u32 = v1559 << 1 as u64;
    let mut v1561: u32 = v1560 ^ v1559;
    let mut v1562: u8 = ((v1560 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1563: u8 = v1560 as u8;
    let mut v1564: u8 = (v1563 as u64 >> 4 as u64)
        as u8;
    let mut v1565: u8 = v1564 ^ v1563;
    let mut v1566: u8 = (v1565 as u64 >> 2 as u64)
        as u8;
    let mut v1567: u8 = v1566 ^ v1565;
    let mut v1568: u8 = (v1567 as u64 >> 1 as u64)
        as u8;
    let mut v1569: u8 = v1568 ^ v1567;
    let mut v1570: u64 = v1560 as u64;
    prefix_write_sized::<4>(ctx, (*s).v109, v1570);
    let mut v1572: u64 = prefix_read_sized::<8>(ctx, (*s).v219);
    let mut v1573: u64 = v1572 << 1 as u64;
    let mut v1574: u64 = v1573 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v247, v1574);
    let mut v1576: u64 = prefix_read_sized::<8>(ctx, (*s).v272);
    let mut v1577: u64 = v1576 << 1 as u64;
    let mut v1578: u64 = v1577 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v74, v1578);
    let mut v1580: u64 = prefix_read_sized::<8>(ctx, (*s).v349);
    let mut v1581: u64 = v1580 << 1 as u64;
    let mut v1582: u64 = v1581 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v81, v1582);
    let mut v1584: u64 = prefix_read_sized::<8>(ctx, (*s).v419);
    let mut v1585: u64 = v1584 << 1 as u64;
    let mut v1586: u64 = v1585 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v274, v1586);
    let mut v1588: u64 = prefix_read_sized::<8>(ctx, (*s).v480);
    let mut v1589: u64 = v1588 << 1 as u64;
    let mut v1590: u64 = v1589 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v276, v1590);
    let mut v1592: u64 = prefix_read_sized::<8>(ctx, (*s).v542);
    let mut v1593: u64 = v1592 << 1 as u64;
    let mut v1594: u64 = v1593 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v278, v1594);
    let mut v1596: u64 = prefix_read_sized::<8>(ctx, (*s).v624);
    let mut v1597: u64 = v1596 << 1 as u64;
    let mut v1598: u64 = v1597 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v130, v1598);
    let mut v1600: u64 = prefix_read_sized::<8>(ctx, (*s).v706);
    let mut v1601: u64 = v1600 << 1 as u64;
    let mut v1602: u64 = v1601 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v335, v1602);
    let mut v1604: u64 = prefix_read_sized::<8>(ctx, (*s).v782);
    let mut v1605: u64 = v1604 << 1 as u64;
    let mut v1606: u64 = v1605 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v351, v1606);
    let mut v1608: u64 = prefix_read_sized::<8>(ctx, (*s).v860);
    let mut v1609: u64 = v1608 << 1 as u64;
    let mut v1610: u64 = v1609 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v358, v1610);
    let mut v1612: u64 = prefix_read_sized::<8>(ctx, (*s).v952);
    let mut v1613: u64 = v1612 << 1 as u64;
    let mut v1614: u64 = v1613 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v386, v1614);
    let mut v1616: u64 = prefix_read_sized::<8>(ctx, (*s).v1030);
    let mut v1617: u64 = v1616 << 1 as u64;
    let mut v1618: u64 = v1617 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v407, v1618);
    let mut v1620: u64 = (*s)
        .v5
        .wrapping_add(18446744073709546256 as u64);
    prefix_write_sized::<8>(ctx, v1620, (*s).v1102);
    let mut v1622: u32 = (((*s).v1101 as u64) << 1 as u64)
        as u32;
    let mut v1623: u64 = v1622 as u64;
    prefix_write_sized::<4>(ctx, (*s).v421, v1623);
    let mut v1625: u64 = (*s)
        .v5
        .wrapping_add(18446744073709546328 as u64);
    prefix_write_sized::<8>(ctx, v1625, (*s).v1176);
    let mut v1627: u32 = (((*s).v1175 as u64) << 1 as u64)
        as u32;
    let mut v1628: u64 = v1627 as u64;
    prefix_write_sized::<4>(ctx, (*s).v428, v1628);
    prefix_write_sized::<8>(ctx, v1538, v1554);
    let mut v1631: u32 = v1553 << 1 as u64;
    let mut v1632: u64 = v1631 as u64;
    let mut v1633: u32 = (((*s).v1324 as u64) << 1 as u64)
        as u32;
    let mut v1634: u64 = v1633 as u64;
    prefix_write_sized::<4>(ctx, (*s).v468, v1634);
    let mut v1636: u64 = (*s)
        .v5
        .wrapping_add(18446744073709547088 as u64);
    prefix_write_sized::<8>(ctx, v1636, v1400);
    let mut v1638: u32 = v1399 << 1 as u64;
    let mut v1639: u64 = v1638 as u64;
    prefix_write_sized::<4>(ctx, (*s).v482, v1639);
    let mut v1641: u64 = (*s)
        .v5
        .wrapping_add(18446744073709546216 as u64);
    prefix_write_sized::<8>(ctx, v1641, v1465);
    let mut v1643: u32 = v1464 << 1 as u64;
    let mut v1644: u64 = v1643 as u64;
    prefix_write_sized::<4>(ctx, (*s).v511, v1644);
    let mut v1646: u32 = v1536 << 1 as u64;
    let mut v1647: u64 = v1646 as u64;
    let mut v1648: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<4>(ctx, v1648, v1647);
    let mut v1650: u64 = (*s)
        .p1
        .wrapping_add(3023424 as u64);
    *(*s).p0 = v1550;
    *(*s).v325 = v1400;
    *(*s).v324 = v1647;
    *(*s).v0 = 577793542 as u64;
    *(*s).v2 = v1465;
    *(*s).v323 = v1548;
    *(*s).v4 = (*s).v5;
    *(*s).v6 = (*s).v7;
    *(*s).v8 = v1632;
    *(*s).v322 = v1541;
    *(*s).v10 = v1650;
    *(*s).v12 = v1572;
    *(*s).v14 = v1584;
    *(*s).v321 = v1558;
    *(*s).v320 = (*s).v1325;
    *(*s).v16 = v1537;
    let mut v1667: u64 = v1558 >> 31 as u64;
    let mut v1668: u64 = v1667 & (1 as u64);
    let mut v1669: u8 = v1569 << 2 as u64;
    let mut v1670: u8 = v1669 & 4u8;
    let mut v1671: u8 = v1670 ^ 4u8;
    let mut v1672: u64 = v1671 as u64;
    let mut v1673: u64 = (if v1562 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1674: u32 = (v1560 as u64 >> 24 as u64)
        as u32;
    let mut v1675: u32 = v1674 & 128u32;
    let mut v1676: u64 = v1675 as u64;
    let mut v1677: u32 = (v1561 as u64 >> 20 as u64)
        as u32;
    let mut v1678: u32 = v1677 & 2048u32;
    let mut v1679: u64 = v1678 as u64;
    let mut v1680: u64 = v1673 | v1668;
    let mut v1681: u64 = v1680 | v1676;
    let mut v1682: u64 = v1681 | v1679;
    let mut v1683: u64 = v1682 | v1672;
    *(*s).v319 = v1683;
    *(*s).v318 = 2245 as u64;
    let mut v1686: u64 = v1548.wrapping_sub((*s).p1);
    (*s).result = v1686;
    return 0xffffffff as u32;
}
