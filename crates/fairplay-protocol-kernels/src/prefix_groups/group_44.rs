#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_key_setup_2ecd05_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2ecd05_chunk_1(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_key_setup_2ecd05_state,
) -> u32 {
    let mut v1386: u32 = (((*s).v1385 as u64) << 1 as u64)
        as u32;
    let mut v1387: u32 = v1386 & 106u32;
    let mut v1388: u32 = ((*s).v1385 as u64)
        .wrapping_add(1224596277 as u64) as u32;
    let mut v1389: u32 = v1388.wrapping_sub(v1387);
    let mut v1390: u32 = ((*s).v1380 as u64
        ^ (966290794 as u64)) as u32;
    let mut v1391: u32 = v1389 ^ 1224596277u32;
    let mut v1392: u32 = v1390 | v1391;
    let mut v1393: u32 = v1392 << 1 as u64;
    let mut v1394: u32 = v1393 & 6159600u32;
    let mut v1395: u32 = v1392.wrapping_sub(v1394);
    let mut v1396: u32 = v1395 << 8 as u64;
    let mut v1397: u32 = v1396.wrapping_add(2935912448u32);
    let mut v1398: u32 = v1397 ^ 2935912448u32;
    let mut v1399: u32 = v1398 << 1 as u64;
    let mut v1400: u32 = v1399 & 3157718016u32;
    let mut v1401: u32 = v1398.wrapping_add(1578859175u32);
    let mut v1402: u32 = v1401.wrapping_sub(v1400);
    let mut v1403: u64 = v1402 as u64;
    let mut v1404: u64 = (*s)
        .v9
        .wrapping_add(18446744073709550928 as u64);
    prefix_write_sized::<8>(ctx, v1404, v1403);
    let mut v1406: u64 = (*s)
        .v474
        .wrapping_add(5811 as u64);
    let mut v1407: u64 = prefix_read_sized::<1>(ctx, v1406);
    let mut v1408: u32 = v1407 as u32;
    let mut v1409: u32 = v1408 & 255u32;
    let mut v1410: u32 = v1409 ^ 50u32;
    let mut v1411: u32 = v1410 << 1 as u64;
    let mut v1412: u32 = v1411 & 416u32;
    let mut v1413: u32 = v1410.wrapping_sub(v1412);
    let mut v1414: u64 = (*s)
        .v908
        .wrapping_add(1548 as u64);
    let mut v1415: u64 = prefix_read_sized::<1>(ctx, v1414);
    let mut v1416: u32 = v1415 as u32;
    let mut v1417: u32 = v1416 & 255u32;
    let mut v1418: u32 = v1417 ^ 50u32;
    let mut v1419: u32 = v1418 << 1 as u64;
    let mut v1420: u32 = v1419 & 328u32;
    let mut v1421: u32 = v1418.wrapping_sub(v1420);
    let mut v1422: u32 = v1413 << 16 as u64;
    let mut v1423: u32 = v1422.wrapping_add(1137704960u32);
    let mut v1424: u32 = v1423 ^ 1137704960u32;
    let mut v1425: u32 = v1424 << 1 as u64;
    let mut v1426: u32 = v1425 & 1780219904u32;
    let mut v1427: u32 = v1424.wrapping_add(1963892035u32);
    let mut v1428: u32 = v1427.wrapping_sub(v1426);
    let mut v1429: u32 = v1421 << 8 as u64;
    let mut v1430: u32 = v1429.wrapping_add(217883648u32);
    let mut v1431: u32 = v1430 ^ 217883648u32;
    let mut v1432: u32 = v1431 << 1 as u64;
    let mut v1433: u32 = v1432 & 419859456u32;
    let mut v1434: u32 = v1431.wrapping_add(1283671628u32);
    let mut v1435: u32 = v1434.wrapping_sub(v1433);
    let mut v1436: u32 = v1428 ^ 1963892035u32;
    let mut v1437: u32 = v1435 ^ 1283671628u32;
    let mut v1438: u32 = v1437 | v1436;
    let mut v1439: u32 = v1438 << 1 as u64;
    let mut v1440: u32 = v1439 & 1443475080u32;
    let mut v1441: u32 = v1438.wrapping_add(1795479364u32);
    let mut v1442: u32 = v1441.wrapping_sub(v1440);
    let mut v1443: u64 = (*s)
        .v567
        .wrapping_add(6016 as u64);
    let mut v1444: u64 = prefix_read_sized::<1>(ctx, v1443);
    let mut v1445: u32 = v1444 as u32;
    let mut v1446: u32 = v1445 & 255u32;
    let mut v1447: u32 = v1446 ^ 50u32;
    let mut v1448: u32 = v1447 << 1 as u64;
    let mut v1449: u32 = v1448 & 382u32;
    let mut v1450: u32 = v1447.wrapping_add(258585791u32);
    let mut v1451: u32 = v1450.wrapping_sub(v1449);
    let mut v1452: u32 = v1442 ^ 1795479364u32;
    let mut v1453: u32 = v1451 ^ 258585791u32;
    let mut v1454: u32 = v1452 | v1453;
    let mut v1455: u32 = v1454 << 1 as u64;
    let mut v1456: u32 = v1455 & 6593364u32;
    let mut v1457: u32 = v1454.wrapping_sub(v1456);
    let mut v1458: u32 = v1457 << 8 as u64;
    let mut v1459: u32 = v1458.wrapping_add(843950592u32);
    let mut v1460: u32 = v1459 ^ 843950592u32;
    let mut v1461: u32 = v1460 << 1 as u64;
    let mut v1462: u32 = v1461 & 1494177280u32;
    let mut v1463: u32 = v1460.wrapping_add(747088730u32);
    let mut v1464: u32 = v1463.wrapping_sub(v1462);
    let mut v1465: u64 = (*s)
        .v474
        .wrapping_add(3998 as u64);
    let mut v1466: u64 = prefix_read_sized::<1>(ctx, v1465);
    let mut v1467: u64 = v1466 & (255 as u64);
    let mut v1468: u64 = v1467 ^ (50 as u64);
    let mut v1469: u64 = v1468 << 1 as u64;
    let mut v1470: u64 = v1469 & (426 as u64);
    let mut v1471: u64 = v1468.wrapping_sub(v1470);
    let mut v1472: u32 = v1471 as u32;
    let mut v1473: u32 = v1472.wrapping_add(445613013u32);
    let mut v1474: u32 = v1464 ^ 747088730u32;
    let mut v1475: u32 = v1473 ^ 445613013u32;
    let mut v1476: u32 = v1474 | v1475;
    let mut v1477: u64 = v1476 as u64;
    let mut v1478: u64 = (*s)
        .v9
        .wrapping_add(18446744073709551376 as u64);
    let mut v1479: u64 = prefix_read_sized::<8>(ctx, v1478);
    let mut v1480: u64 = v1479
        .wrapping_add(84 as u64);
    let mut v1481: u64 = prefix_read_sized::<1>(ctx, v1480);
    let mut v1482: u32 = v1481 as u32;
    let mut v1483: u32 = v1482 & 255u32;
    let mut v1484: u32 = v1483 ^ 50u32;
    let mut v1485: u32 = v1484 << 1 as u64;
    let mut v1486: u32 = v1485 & 436u32;
    let mut v1487: u32 = v1484.wrapping_sub(v1486);
    let mut v1488: u64 = prefix_read_sized::<8>(ctx, (*s).v896);
    let mut v1489: u64 = v1488
        .wrapping_add(501 as u64);
    let mut v1490: u64 = prefix_read_sized::<1>(ctx, v1489);
    let mut v1491: u32 = v1490 as u32;
    let mut v1492: u32 = v1491 & 255u32;
    let mut v1493: u32 = v1492 ^ 50u32;
    let mut v1494: u32 = v1492 << 1 as u64;
    let mut v1495: u32 = v1494 & 272u32;
    let mut v1496: u32 = v1493.wrapping_sub(v1495);
    let mut v1497: u32 = v1487 << 16 as u64;
    let mut v1498: u32 = v1497.wrapping_add(1440350208u32);
    let mut v1499: u32 = v1498 ^ 1440350208u32;
    let mut v1500: u32 = v1499 << 1 as u64;
    let mut v1501: u32 = v1500 & 115998720u32;
    let mut v1502: u32 = v1499.wrapping_add(1131756077u32);
    let mut v1503: u32 = v1502.wrapping_sub(v1501);
    let mut v1504: u32 = v1496 << 8 as u64;
    let mut v1505: u32 = v1504.wrapping_add(2139326464u32);
    let mut v1506: u32 = v1505 ^ 2139326464u32;
    let mut v1507: u32 = v1506 << 1 as u64;
    let mut v1508: u32 = v1507 & 1334150656u32;
    let mut v1509: u32 = v1506.wrapping_add(667075568u32);
    let mut v1510: u32 = v1509.wrapping_sub(v1508);
    let mut v1511: u32 = v1503 ^ 1131756077u32;
    let mut v1512: u32 = v1510 ^ 667075568u32;
    let mut v1513: u32 = v1512 | v1511;
    let mut v1514: u32 = v1513 << 1 as u64;
    let mut v1515: u32 = v1514 & 1120206902u32;
    let mut v1516: u32 = v1513.wrapping_add(560103451u32);
    let mut v1517: u32 = v1516.wrapping_sub(v1515);
    let mut v1518: u64 = prefix_read_sized::<8>(ctx, (*s).v467);
    let mut v1519: u64 = v1518
        .wrapping_add(2481 as u64);
    let mut v1520: u64 = prefix_read_sized::<1>(ctx, v1519);
    let mut v1521: u32 = v1520 as u32;
    let mut v1522: u32 = v1521 & 255u32;
    let mut v1523: u32 = v1522 ^ 50u32;
    let mut v1524: u32 = v1523 << 1 as u64;
    let mut v1525: u32 = v1524 & 252u32;
    let mut v1526: u32 = v1523.wrapping_add(1173728382u32);
    let mut v1527: u32 = v1526.wrapping_sub(v1525);
    let mut v1528: u32 = v1517 ^ 560103451u32;
    let mut v1529: u32 = v1527 ^ 1173728382u32;
    let mut v1530: u32 = v1528 | v1529;
    let mut v1531: u32 = v1530 << 1 as u64;
    let mut v1532: u32 = v1531 & 4387822u32;
    let mut v1533: u32 = v1530.wrapping_sub(v1532);
    let mut v1534: u32 = v1533 << 8 as u64;
    let mut v1535: u32 = v1534.wrapping_add(561641216u32);
    let mut v1536: u32 = v1535 ^ 561641216u32;
    let mut v1537: u32 = v1536 << 1 as u64;
    let mut v1538: u32 = v1537 & 3098291712u32;
    let mut v1539: u32 = v1536.wrapping_add(1549145905u32);
    let mut v1540: u32 = v1539.wrapping_sub(v1538);
    let mut v1541: u64 = (*s)
        .v1343
        .wrapping_add(3012 as u64);
    let mut v1542: u64 = prefix_read_sized::<1>(ctx, v1541);
    let mut v1543: u32 = v1542 as u32;
    let mut v1544: u32 = v1543 & 255u32;
    let mut v1545: u32 = v1544 ^ 50u32;
    let mut v1546: u32 = v1544 << 1 as u64;
    let mut v1547: u32 = v1546 & 394u32;
    let mut v1548: u32 = v1545.wrapping_add(610412997u32);
    let mut v1549: u32 = v1548.wrapping_sub(v1547);
    let mut v1550: u32 = v1540 ^ 1549145905u32;
    let mut v1551: u32 = v1549 ^ 610412997u32;
    let mut v1552: u32 = v1550 | v1551;
    let mut v1553: u64 = v1552 as u64;
    let mut v1554: u64 = (*s)
        .v9
        .wrapping_add(18446744073709548784 as u64);
    prefix_write_sized::<8>(ctx, v1554, v1553);
    let mut v1556: u64 = (*s)
        .v9
        .wrapping_add(18446744073709551408 as u64);
    let mut v1557: u64 = prefix_read_sized::<8>(ctx, v1556);
    let mut v1558: u64 = v1557
        .wrapping_add(888 as u64);
    let mut v1559: u64 = prefix_read_sized::<1>(ctx, v1558);
    let mut v1560: u32 = v1559 as u32;
    let mut v1561: u32 = v1560 & 255u32;
    let mut v1562: u32 = v1561 ^ 50u32;
    let mut v1563: u32 = v1562 << 1 as u64;
    let mut v1564: u32 = v1563 & 326u32;
    let mut v1565: u32 = v1562.wrapping_sub(v1564);
    let mut v1566: u64 = (*s)
        .v1343
        .wrapping_add(2587 as u64);
    let mut v1567: u64 = prefix_read_sized::<1>(ctx, v1566);
    let mut v1568: u32 = v1567 as u32;
    let mut v1569: u32 = v1568 & 255u32;
    let mut v1570: u32 = v1569 ^ 50u32;
    let mut v1571: u32 = v1570 << 1 as u64;
    let mut v1572: u32 = v1571 & 378u32;
    let mut v1573: u32 = v1570.wrapping_sub(v1572);
    let mut v1574: u32 = v1565 << 16 as u64;
    let mut v1575: u32 = v1574.wrapping_add(2023948288u32);
    let mut v1576: u32 = v1575 ^ 2023948288u32;
    let mut v1577: u32 = v1576 << 1 as u64;
    let mut v1578: u32 = v1577 & 567541760u32;
    let mut v1579: u32 = v1576.wrapping_add(283821479u32);
    let mut v1580: u32 = v1579.wrapping_sub(v1578);
    let mut v1581: u32 = v1573 << 8 as u64;
    let mut v1582: u32 = v1581.wrapping_add(739032320u32);
    let mut v1583: u32 = v1582 ^ 739032320u32;
    let mut v1584: u32 = v1583 << 1 as u64;
    let mut v1585: u32 = v1584 & 656909312u32;
    let mut v1586: u32 = v1583.wrapping_add(1402196733u32);
    let mut v1587: u32 = v1586.wrapping_sub(v1585);
    let mut v1588: u32 = v1580 ^ 283821479u32;
    let mut v1589: u32 = v1587 ^ 1402196733u32;
    let mut v1590: u32 = v1589 | v1588;
    let mut v1591: u32 = v1590 << 1 as u64;
    let mut v1592: u32 = v1591 & 873772238u32;
    let mut v1593: u32 = v1590.wrapping_add(436886119u32);
    let mut v1594: u32 = v1593.wrapping_sub(v1592);
    let mut v1595: u64 = (*s)
        .v1304
        .wrapping_add(4491 as u64);
    let mut v1596: u64 = prefix_read_sized::<1>(ctx, v1595);
    let mut v1597: u32 = v1596 as u32;
    let mut v1598: u32 = v1597 & 255u32;
    let mut v1599: u32 = v1598 ^ 50u32;
    let mut v1600: u32 = v1599 << 1 as u64;
    let mut v1601: u32 = v1600 & 236u32;
    let mut v1602: u32 = v1599.wrapping_add(1933882230u32);
    let mut v1603: u32 = v1602.wrapping_sub(v1601);
    let mut v1604: u32 = v1594 ^ 436886119u32;
    let mut v1605: u32 = v1603 ^ 1933882230u32;
    let mut v1606: u32 = v1604 | v1605;
    let mut v1607: u32 = v1606 << 1 as u64;
    let mut v1608: u32 = v1607 & 9641952u32;
    let mut v1609: u32 = v1606.wrapping_sub(v1608);
    let mut v1610: u32 = v1609 << 8 as u64;
    let mut v1611: u32 = v1610.wrapping_add(1234169856u32);
    let mut v1612: u32 = v1611 ^ 1234169856u32;
    let mut v1613: u32 = v1612 << 1 as u64;
    let mut v1614: u32 = v1613 & 2605894656u32;
    let mut v1615: u32 = v1612.wrapping_add(1302947559u32);
    let mut v1616: u32 = v1615.wrapping_sub(v1614);
    let mut v1617: u64 = (*s)
        .v451
        .wrapping_add(1859 as u64);
    let mut v1618: u64 = prefix_read_sized::<1>(ctx, v1617);
    let mut v1619: u64 = v1618 & (255 as u64);
    let mut v1620: u64 = v1619 ^ (50 as u64);
    let mut v1621: u64 = v1619 << 1 as u64;
    let mut v1622: u64 = v1621 & (408 as u64);
    let mut v1623: u64 = v1620.wrapping_sub(v1622);
    let mut v1624: u32 = v1623 as u32;
    let mut v1625: u32 = v1624.wrapping_add(125791180u32);
    let mut v1626: u32 = v1616 ^ 1302947559u32;
    let mut v1627: u32 = v1625 ^ 125791180u32;
    let mut v1628: u32 = v1626 | v1627;
    let mut v1629: u64 = v1628 as u64;
    let mut v1630: u64 = (*s)
        .v9
        .wrapping_add(18446744073709549344 as u64);
    prefix_write_sized::<8>(ctx, v1630, v1629);
    let mut v1632: u64 = (*s)
        .v1304
        .wrapping_add(2610 as u64);
    let mut v1633: u64 = prefix_read_sized::<1>(ctx, v1632);
    let mut v1634: u32 = v1633 as u32;
    let mut v1635: u32 = v1634 & 255u32;
    let mut v1636: u32 = v1635 ^ 50u32;
    let mut v1637: u32 = v1636 << 1 as u64;
    let mut v1638: u32 = v1637 & 458u32;
    let mut v1639: u32 = v1636.wrapping_add(1282330341u32);
    let mut v1640: u32 = v1639.wrapping_sub(v1638);
    let mut v1641: u64 = prefix_read_sized::<8>(ctx, (*s).v622);
    let mut v1642: u64 = v1641
        .wrapping_add(5409 as u64);
    let mut v1643: u64 = prefix_read_sized::<1>(ctx, v1642);
    let mut v1644: u32 = v1643 as u32;
    let mut v1645: u32 = v1644 & 255u32;
    let mut v1646: u32 = v1645 ^ 50u32;
    let mut v1647: u32 = v1646 << 1 as u64;
    let mut v1648: u32 = v1647 & 452u32;
    let mut v1649: u32 = v1646.wrapping_sub(v1648);
    let mut v1650: u32 = v1649 << 16 as u64;
    let mut v1651: u32 = v1650.wrapping_add(2548170752u32);
    let mut v1652: u32 = v1651 ^ 2548170752u32;
    let mut v1653: u32 = v1651 & 1572864u32;
    let mut v1654: u32 = v1652 & 2122186752u32;
    let mut v1655: u32 = v1654 ^ v1653;
    let mut v1656: u32 = v1652.wrapping_add(1583788515u32);
    let mut v1657: u32 = v1655 << 1 as u64;
    let mut v1658: u32 = v1656.wrapping_sub(v1657);
    let mut v1659: u32 = ((*s).v1017 as u64
        & (579658752 as u64)) as u32;
    let mut v1660: u32 = ((*s).v1016 as u64)
        .wrapping_add(1363571448 as u64) as u32;
    let mut v1661: u32 = v1660.wrapping_sub(v1659);
    let mut v1662: u32 = v1658 ^ 1583788515u32;
    let mut v1663: u32 = v1661 ^ 1363571448u32;
    let mut v1664: u32 = v1662 | v1663;
    let mut v1665: u32 = v1664 << 1 as u64;
    let mut v1666: u32 = v1665 & 1685015978u32;
    let mut v1667: u32 = v1664.wrapping_add(842507989u32);
    let mut v1668: u32 = v1667.wrapping_sub(v1666);
    let mut v1669: u32 = v1668 ^ 842507989u32;
    let mut v1670: u32 = v1640 ^ 1282330341u32;
    let mut v1671: u32 = v1669 | v1670;
    let mut v1672: u32 = v1671 << 1 as u64;
    let mut v1673: u32 = v1672 & 5120164u32;
    let mut v1674: u32 = v1671.wrapping_sub(v1673);
    let mut v1675: u32 = v1674 << 8 as u64;
    let mut v1676: u32 = v1675.wrapping_add(655380992u32);
    let mut v1677: u32 = v1676 ^ 655380992u32;
    let mut v1678: u32 = v1677 & 1534060032u32;
    let mut v1679: u32 = v1676 & 270336u32;
    let mut v1680: u32 = v1678 ^ v1679;
    let mut v1681: u32 = v1677.wrapping_add(1533789937u32);
    let mut v1682: u32 = v1680 << 1 as u64;
    let mut v1683: u32 = v1681.wrapping_sub(v1682);
    let mut v1684: u64 = (*s)
        .v474
        .wrapping_add(1123 as u64);
    let mut v1685: u64 = prefix_read_sized::<1>(ctx, v1684);
    let mut v1686: u64 = v1685 & (255 as u64);
    let mut v1687: u64 = v1686 ^ (50 as u64);
    let mut v1688: u64 = v1687 << 1 as u64;
    let mut v1689: u64 = v1688 & (332 as u64);
    let mut v1690: u64 = v1687.wrapping_sub(v1689);
    let mut v1691: u32 = v1690 as u32;
    let mut v1692: u32 = v1691.wrapping_add(1503535014u32);
    let mut v1693: u32 = v1683 ^ 1533789937u32;
    let mut v1694: u32 = v1692 ^ 1503535014u32;
    let mut v1695: u32 = v1693 | v1694;
    let mut v1696: u64 = v1695 as u64;
    let mut v1697: u64 = (*s)
        .v9
        .wrapping_add(18446744073709551256 as u64);
    let mut v1698: u64 = prefix_read_sized::<8>(ctx, v1697);
    let mut v1699: u64 = v1698
        .wrapping_add(4294 as u64);
    let mut v1700: u64 = prefix_read_sized::<1>(ctx, v1699);
    let mut v1701: u32 = v1700 as u32;
    let mut v1702: u32 = v1701 & 255u32;
    let mut v1703: u32 = v1702 ^ 50u32;
    let mut v1704: u32 = v1703 << 1 as u64;
    let mut v1705: u32 = v1704 & 316u32;
    let mut v1706: u32 = v1703.wrapping_sub(v1705);
    let mut v1707: u64 = (*s)
        .v451
        .wrapping_add(2792 as u64);
    let mut v1708: u64 = prefix_read_sized::<1>(ctx, v1707);
    let mut v1709: u32 = v1708 as u32;
    let mut v1710: u32 = v1709 & 255u32;
    let mut v1711: u32 = v1710 ^ 50u32;
    let mut v1712: u32 = v1711 << 1 as u64;
    let mut v1713: u32 = v1712 & 64u32;
    let mut v1714: u32 = v1711.wrapping_sub(v1713);
    let mut v1715: u32 = v1706 << 16 as u64;
    let mut v1716: u32 = v1715.wrapping_add(1318977536u32);
    let mut v1717: u32 = v1716 ^ 1318977536u32;
    let mut v1718: u32 = v1717 << 1 as u64;
    let mut v1719: u32 = v1718 & 652869632u32;
    let mut v1720: u32 = v1717.wrapping_add(326444224u32);
    let mut v1721: u32 = v1720.wrapping_sub(v1719);
    let mut v1722: u32 = v1714 << 8 as u64;
    let mut v1723: u32 = v1722.wrapping_add(1868111872u32);
    let mut v1724: u32 = v1723 ^ 1868111872u32;
    let mut v1725: u32 = v1724 << 1 as u64;
    let mut v1726: u32 = v1725 & 1065730048u32;
    let mut v1727: u32 = v1724.wrapping_add(532865136u32);
    let mut v1728: u32 = v1727.wrapping_sub(v1726);
    let mut v1729: u32 = v1721 ^ 326444224u32;
    let mut v1730: u32 = v1728 ^ 532865136u32;
    let mut v1731: u32 = v1730 | v1729;
    let mut v1732: u32 = v1731 << 1 as u64;
    let mut v1733: u32 = v1732 & 2027304172u32;
    let mut v1734: u32 = v1731.wrapping_add(2087393910u32);
    let mut v1735: u32 = v1734.wrapping_sub(v1733);
    let mut v1736: u64 = (*s)
        .v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v1737: u64 = prefix_read_sized::<8>(ctx, v1736);
    let mut v1738: u64 = v1737
        .wrapping_add(152 as u64);
    let mut v1739: u64 = prefix_read_sized::<1>(ctx, v1738);
    let mut v1740: u32 = v1739 as u32;
    let mut v1741: u32 = v1740 & 255u32;
    let mut v1742: u32 = v1741 ^ 50u32;
    let mut v1743: u32 = v1742 << 1 as u64;
    let mut v1744: u32 = v1743 & 424u32;
    let mut v1745: u32 = v1742.wrapping_add(2026245332u32);
    let mut v1746: u32 = v1745.wrapping_sub(v1744);
    let mut v1747: u32 = v1735 ^ 2087393910u32;
    let mut v1748: u32 = v1746 ^ 2026245332u32;
    let mut v1749: u32 = v1747 | v1748;
    let mut v1750: u32 = v1749 << 1 as u64;
    let mut v1751: u32 = v1750 & 2462350u32;
    let mut v1752: u32 = v1749.wrapping_sub(v1751);
    let mut v1753: u32 = v1752 << 8 as u64;
    let mut v1754: u32 = v1753.wrapping_add(315180800u32);
    let mut v1755: u32 = v1754 ^ 315180800u32;
    let mut v1756: u32 = v1755 << 1 as u64;
    let mut v1757: u32 = v1756 & 1961572864u32;
    let mut v1758: u32 = v1755.wrapping_add(980786624u32);
    let mut v1759: u32 = v1758.wrapping_sub(v1757);
    let mut v1760: u64 = prefix_read_sized::<8>(ctx, v1404);
    let mut v1761: u32 = v1760 as u32;
    let mut v1762: u32 = v1761 ^ 1578859175u32;
    let mut v1763: u32 = ((*s).v1341 as u64
        ^ (914172132 as u64)) as u32;
    let mut v1764: u32 = v1762 | v1763;
    let mut v1765: u64 = v1764 as u64;
    let mut v1766: u32 = v1759 ^ 980786624u32;
    let mut v1767: u32 = v1766 | v1763;
    let mut v1768: u64 = v1767 as u64;
    let mut v1769: u64 = (*s)
        .v451
        .wrapping_add(6122 as u64);
    let mut v1770: u64 = prefix_read_sized::<1>(ctx, v1769);
    let mut v1771: u64 = v1770 & (255 as u64);
    let mut v1772: u64 = v1771 ^ (50 as u64);
    let mut v1773: u64 = v1772 << 1 as u64;
    let mut v1774: u64 = v1773 & (276 as u64);
    let mut v1775: u64 = v1772.wrapping_sub(v1774);
    let mut v1776: u32 = v1775 as u32;
    let mut v1777: u32 = v1776.wrapping_add(437841290u32);
    let mut v1778: u64 = prefix_read_sized::<8>(ctx, (*s).v1150);
    let mut v1779: u64 = v1778
        .wrapping_add(2519 as u64);
    let mut v1780: u64 = prefix_read_sized::<1>(ctx, v1779);
    let mut v1781: u32 = v1780 as u32;
    let mut v1782: u32 = v1781 & 255u32;
    let mut v1783: u32 = v1782 ^ 50u32;
    let mut v1784: u32 = v1783 << 1 as u64;
    let mut v1785: u32 = v1784 & 334u32;
    let mut v1786: u32 = v1783.wrapping_sub(v1785);
    let mut v1787: u64 = v1737
        .wrapping_add(1472 as u64);
    let mut v1788: u64 = prefix_read_sized::<1>(ctx, v1787);
    let mut v1789: u32 = v1788 as u32;
    let mut v1790: u32 = v1789 & 255u32;
    let mut v1791: u32 = v1790 ^ 50u32;
    let mut v1792: u32 = v1791 << 1 as u64;
    let mut v1793: u32 = v1792 & 4u32;
    let mut v1794: u32 = v1791.wrapping_sub(v1793);
    let mut v1795: u32 = v1786 << 16 as u64;
    let mut v1796: u32 = v1795.wrapping_add(2644967424u32);
    let mut v1797: u32 = v1796 ^ 2644967424u32;
    let mut v1798: u32 = v1797 << 1 as u64;
    let mut v1799: u32 = v1798 & 1027997696u32;
    let mut v1800: u32 = v1797.wrapping_add(514048009u32);
    let mut v1801: u32 = v1800.wrapping_sub(v1799);
    let mut v1802: u32 = v1794 << 8 as u64;
    let mut v1803: u32 = v1802.wrapping_add(171573760u32);
    let mut v1804: u32 = v1803 ^ 171573760u32;
    let mut v1805: u32 = v1804 << 1 as u64;
    let mut v1806: u32 = v1805 & 744729088u32;
    let mut v1807: u32 = v1804.wrapping_add(372364642u32);
    let mut v1808: u32 = v1807.wrapping_sub(v1806);
    let mut v1809: u32 = v1801 ^ 514048009u32;
    let mut v1810: u32 = v1808 ^ 372364642u32;
    let mut v1811: u32 = v1810 | v1809;
    let mut v1812: u32 = v1811 << 1 as u64;
    let mut v1813: u32 = v1812 & 737528334u32;
    let mut v1814: u32 = v1811.wrapping_add(1442505991u32);
    let mut v1815: u32 = v1814.wrapping_sub(v1813);
    let mut v1816: u64 = prefix_read_sized::<8>(ctx, (*s).v841);
    let mut v1817: u64 = v1816
        .wrapping_add(1237 as u64);
    let mut v1818: u64 = prefix_read_sized::<1>(ctx, v1817);
    let mut v1819: u32 = v1818 as u32;
    let mut v1820: u32 = v1819 & 255u32;
    let mut v1821: u32 = v1820 ^ 50u32;
    let mut v1822: u32 = v1820 << 1 as u64;
    let mut v1823: u32 = v1822 & 402u32;
    let mut v1824: u32 = v1821.wrapping_add(1376765897u32);
    let mut v1825: u32 = v1824.wrapping_sub(v1823);
    let mut v1826: u32 = v1815 ^ 1442505991u32;
    let mut v1827: u32 = v1825 ^ 1376765897u32;
    let mut v1828: u32 = v1826 | v1827;
    let mut v1829: u32 = v1828 << 1 as u64;
    let mut v1830: u32 = v1829 & 11005604u32;
    let mut v1831: u32 = v1828.wrapping_sub(v1830);
    let mut v1832: u32 = v1831 << 8 as u64;
    let mut v1833: u32 = v1832.wrapping_add(1408717312u32);
    let mut v1834: u32 = v1833 ^ 1408717312u32;
    let mut v1835: u32 = v1834 << 1 as u64;
    let mut v1836: u32 = v1835 & 1292191232u32;
    let mut v1837: u32 = v1834.wrapping_add(646095797u32);
    let mut v1838: u32 = v1837.wrapping_sub(v1836);
    let mut v1839: u32 = v1838 ^ 646095797u32;
    let mut v1840: u32 = v1777 ^ 437841290u32;
    let mut v1841: u32 = v1839 | v1840;
    let mut v1842: u64 = v1841 as u64;
    let mut v1843: u64 = (*s)
        .v9
        .wrapping_add(18446744073709551352 as u64);
    let mut v1844: u64 = prefix_read_sized::<8>(ctx, v1843);
    let mut v1845: u64 = v1844 << 32 as u64;
    let mut v1846: u64 = (*s)
        .p1
        .wrapping_add(29520 as u64);
    let mut v1847: u64 = (v1845 as i64 >> 30 as u64)
        as u64;
    let mut v1848: u64 = v1847.wrapping_add(v1846);
    let mut v1849: u64 = prefix_read_sized::<4>(ctx, v1848);
    let mut v1850: u64 = v1849 << 32 as u64;
    let mut v1851: u64 = (v1850 as i64 >> 32 as u64)
        as u64;
    let mut v1852: u64 = (*s)
        .p1
        .wrapping_add(3067141 as u64);
    let mut v1853: u64 = v1852.wrapping_add(v1851);
    let mut v1854: u64 = v1844
        .wrapping_add(4294967290 as u64);
    let mut v1855: u64 = v1854 & (4294967295 as u64);
    let mut v1856: u64 = prefix_read_sized::<8>(ctx, (*s).v125);
    let mut v1857: u32 = v1856 as u32;
    let mut v1858: u32 = v1857 << 1 as u64;
    let mut v1859: u32 = v1858 ^ v1857;
    let mut v1860: u8 = ((v1858 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1861: u8 = v1858 as u8;
    let mut v1862: u8 = (v1861 as u64 >> 4 as u64)
        as u8;
    let mut v1863: u8 = v1862 ^ v1861;
    let mut v1864: u8 = (v1863 as u64 >> 2 as u64)
        as u8;
    let mut v1865: u8 = v1864 ^ v1863;
    let mut v1866: u8 = (v1865 as u64 >> 1 as u64)
        as u8;
    let mut v1867: u8 = v1866 ^ v1865;
    let mut v1868: u64 = v1858 as u64;
    let mut v1869: u64 = (*s)
        .v9
        .wrapping_add(18446744073709550864 as u64);
    prefix_write_sized::<4>(ctx, v1869, v1868);
    let mut v1871: u64 = prefix_read_sized::<8>(ctx, (*s).v191);
    let mut v1872: u64 = v1871 << 1 as u64;
    let mut v1873: u64 = v1872 & (4294967294 as u64);
    let mut v1874: u64 = (*s)
        .v9
        .wrapping_add(18446744073709550952 as u64);
    prefix_write_sized::<4>(ctx, v1874, v1873);
    let mut v1876: u64 = prefix_read_sized::<8>(ctx, (*s).v250);
    let mut v1877: u64 = v1876 << 1 as u64;
    let mut v1878: u64 = v1877 & (4294967294 as u64);
    let mut v1879: u64 = (*s)
        .v9
        .wrapping_add(18446744073709550896 as u64);
    prefix_write_sized::<4>(ctx, v1879, v1878);
    let mut v1881: u64 = prefix_read_sized::<8>(ctx, (*s).v316);
    let mut v1882: u64 = v1881 << 1 as u64;
    let mut v1883: u64 = v1882 & (4294967294 as u64);
    let mut v1884: u64 = (*s)
        .v9
        .wrapping_add(18446744073709550976 as u64);
    prefix_write_sized::<4>(ctx, v1884, v1883);
    let mut v1886: u64 = prefix_read_sized::<8>(ctx, (*s).v384);
    let mut v1887: u64 = v1886 << 1 as u64;
    let mut v1888: u64 = v1887 & (4294967294 as u64);
    let mut v1889: u64 = (*s)
        .v9
        .wrapping_add(18446744073709550992 as u64);
    prefix_write_sized::<4>(ctx, v1889, v1888);
    let mut v1891: u64 = prefix_read_sized::<8>(ctx, (*s).v448);
    let mut v1892: u64 = v1891 << 1 as u64;
    let mut v1893: u64 = v1892 & (4294967294 as u64);
    let mut v1894: u64 = (*s)
        .v9
        .wrapping_add(18446744073709550936 as u64);
    prefix_write_sized::<4>(ctx, v1894, v1893);
    let mut v1896: u64 = prefix_read_sized::<8>(ctx, (*s).v532);
    let mut v1897: u64 = v1896 << 1 as u64;
    let mut v1898: u64 = v1897 & (4294967294 as u64);
    let mut v1899: u64 = (*s)
        .v9
        .wrapping_add(18446744073709550968 as u64);
    prefix_write_sized::<4>(ctx, v1899, v1898);
    let mut v1901: u64 = prefix_read_sized::<8>(ctx, (*s).v612);
    let mut v1902: u64 = v1901 << 1 as u64;
    let mut v1903: u64 = v1902 & (4294967294 as u64);
    let mut v1904: u64 = (*s)
        .v9
        .wrapping_add(18446744073709551000 as u64);
    prefix_write_sized::<4>(ctx, v1904, v1903);
    let mut v1906: u64 = prefix_read_sized::<8>(ctx, (*s).v688);
    let mut v1907: u64 = v1906 << 1 as u64;
    let mut v1908: u64 = v1907 & (4294967294 as u64);
    let mut v1909: u64 = (*s)
        .v9
        .wrapping_add(18446744073709550960 as u64);
    prefix_write_sized::<4>(ctx, v1909, v1908);
    let mut v1911: u64 = prefix_read_sized::<8>(ctx, (*s).v755);
    let mut v1912: u64 = v1911 << 1 as u64;
    let mut v1913: u64 = v1912 & (4294967294 as u64);
    let mut v1914: u64 = (*s)
        .v9
        .wrapping_add(18446744073709551024 as u64);
    prefix_write_sized::<4>(ctx, v1914, v1913);
    let mut v1916: u64 = prefix_read_sized::<8>(ctx, (*s).v829);
    let mut v1917: u64 = v1916 << 1 as u64;
    let mut v1918: u64 = v1917 & (4294967294 as u64);
    let mut v1919: u64 = (*s)
        .v9
        .wrapping_add(18446744073709551080 as u64);
    prefix_write_sized::<4>(ctx, v1919, v1918);
    let mut v1921: u64 = prefix_read_sized::<8>(ctx, (*s).v922);
    let mut v1922: u64 = v1921 << 1 as u64;
    let mut v1923: u64 = v1922 & (4294967294 as u64);
    let mut v1924: u64 = (*s)
        .v9
        .wrapping_add(18446744073709551016 as u64);
    prefix_write_sized::<4>(ctx, v1924, v1923);
    let mut v1926: u64 = prefix_read_sized::<8>(ctx, (*s).v987);
    let mut v1927: u64 = v1926 << 1 as u64;
    let mut v1928: u64 = v1927 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v45, v1928);
    let mut v1930: u64 = prefix_read_sized::<8>(ctx, (*s).v1063);
    let mut v1931: u64 = v1930 << 1 as u64;
    let mut v1932: u64 = v1931 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v38, v1932);
    let mut v1934: u64 = prefix_read_sized::<8>(ctx, (*s).v1139);
    let mut v1935: u64 = v1934 << 1 as u64;
    let mut v1936: u64 = v1935 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v52, v1936);
    let mut v1938: u64 = prefix_read_sized::<8>(ctx, (*s).v1207);
    let mut v1939: u64 = v1938 << 1 as u64;
    let mut v1940: u64 = v1939 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v31, v1940);
    let mut v1942: u32 = (((*s).v1276 as u64) << 1 as u64)
        as u32;
    let mut v1943: u64 = v1942 as u64;
    prefix_write_sized::<4>(ctx, (*s).v158, v1943);
    let mut v1945: u64 = prefix_read_sized::<8>(ctx, (*s).v1331);
    let mut v1946: u64 = v1945 << 1 as u64;
    let mut v1947: u64 = v1946 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v225, v1947);
    prefix_write_sized::<8>(ctx, v1404, v1765);
    let mut v1950: u32 = v1764 << 1 as u64;
    let mut v1951: u64 = v1950 as u64;
    prefix_write_sized::<4>(ctx, (*s).v57, v1951);
    let mut v1953: u64 = (*s)
        .v9
        .wrapping_add(18446744073709544200 as u64);
    prefix_write_sized::<8>(ctx, v1953, v1477);
    let mut v1955: u32 = v1476 << 1 as u64;
    let mut v1956: u64 = v1955 as u64;
    prefix_write_sized::<4>(ctx, (*s).v64, v1956);
    let mut v1958: u64 = prefix_read_sized::<8>(ctx, v1554);
    let mut v1959: u64 = v1958 << 1 as u64;
    let mut v1960: u64 = v1959 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v283, v1960);
    let mut v1962: u64 = prefix_read_sized::<8>(ctx, v1630);
    let mut v1963: u64 = v1962 << 1 as u64;
    let mut v1964: u64 = v1963 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v179, v1964);
    let mut v1966: u32 = v1695 << 1 as u64;
    let mut v1967: u64 = v1966 as u64;
    prefix_write_sized::<4>(ctx, (*s).v92, v1967);
    let mut v1969: u64 = (*s)
        .v9
        .wrapping_add(18446744073709544208 as u64);
    prefix_write_sized::<8>(ctx, v1969, v1768);
    let mut v1971: u32 = v1767 << 1 as u64;
    let mut v1972: u64 = v1971 as u64;
    prefix_write_sized::<4>(ctx, (*s).v304, v1972);
    let mut v1974: u64 = (*s)
        .v9
        .wrapping_add(18446744073709544328 as u64);
    prefix_write_sized::<8>(ctx, v1974, v1842);
    let mut v1976: u32 = v1841 << 1 as u64;
    let mut v1977: u64 = v1976 as u64;
    prefix_write_sized::<4>(ctx, (*s).v323, v1977);
    let mut v1979: u64 = (*s)
        .p1
        .wrapping_add(3074352 as u64);
    let mut v1980: u64 = v1853.wrapping_sub((*s).p1);
    *(*s).p0 = v1855;
    *(*s).v0 = v1768;
    *(*s).v2 = 621791937 as u64;
    *(*s).v3 = v1846;
    *(*s).v5 = v1853;
    *(*s).v6 = v1696;
    *(*s).v8 = (*s).v9;
    *(*s).v10 = (*s).v11;
    *(*s).v12 = v1979;
    *(*s).v14 = v1846;
    *(*s).v16 = v1871;
    *(*s).v18 = (*s).v1277;
    *(*s).v20 = v1696;
    *(*s).v21 = v1886;
    *(*s).v23 = v1926;
    *(*s).v25 = v1906;
    let mut v1997: u64 = v1856 >> 31 as u64;
    let mut v1998: u64 = v1997 & (1 as u64);
    let mut v1999: u8 = v1867 << 2 as u64;
    let mut v2000: u8 = v1999 & 4u8;
    let mut v2001: u8 = v2000 ^ 4u8;
    let mut v2002: u64 = v2001 as u64;
    let mut v2003: u64 = (if v1860 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v2004: u32 = (v1858 as u64 >> 24 as u64)
        as u32;
    let mut v2005: u32 = v2004 & 128u32;
    let mut v2006: u64 = v2005 as u64;
    let mut v2007: u32 = (v1859 as u64 >> 20 as u64)
        as u32;
    let mut v2008: u32 = v2007 & 2048u32;
    let mut v2009: u64 = v2008 as u64;
    let mut v2010: u64 = v2003 | v1998;
    let mut v2011: u64 = v2010 | v2006;
    let mut v2012: u64 = v2011 | v2009;
    let mut v2013: u64 = v2012 | v2002;
    *(*s).v27 = v2013;
    *(*s).v28 = 2245 as u64;
    (*s).result = v1980;
    return 0xffffffff as u32;
}
