#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_key_setup_2ef0d8_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2ef0d8_chunk_1(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_key_setup_2ef0d8_state,
) -> u32 {
    let mut v1397: u32 = (((*s).v1388 as u64)
        << 16 as u64) as u32;
    let mut v1398: u32 = v1397.wrapping_add(3442999296u32);
    let mut v1399: u32 = v1398 ^ 3442999296u32;
    let mut v1400: u32 = v1399 << 1 as u64;
    let mut v1401: u32 = v1400 & 1325924352u32;
    let mut v1402: u32 = v1399.wrapping_add(1736762896u32);
    let mut v1403: u32 = v1402.wrapping_sub(v1401);
    let mut v1404: u32 = (((*s).v1396 as u64) << 8 as u64)
        as u32;
    let mut v1405: u32 = v1404.wrapping_add(2398040320u32);
    let mut v1406: u32 = v1405 ^ 2398040320u32;
    let mut v1407: u32 = v1406 << 1 as u64;
    let mut v1408: u32 = v1407 & 145832960u32;
    let mut v1409: u32 = v1406.wrapping_add(1146658443u32);
    let mut v1410: u32 = v1409.wrapping_sub(v1408);
    let mut v1411: u32 = v1403 ^ 1736762896u32;
    let mut v1412: u32 = v1410 ^ 1146658443u32;
    let mut v1413: u32 = v1412 | v1411;
    let mut v1414: u32 = v1413 << 1 as u64;
    let mut v1415: u32 = v1414 & 1517821514u32;
    let mut v1416: u32 = v1413.wrapping_add(1832652581u32);
    let mut v1417: u32 = v1416.wrapping_sub(v1415);
    let mut v1418: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551400 as u64);
    let mut v1419: u64 = prefix_read_sized::<8>(ctx, v1418);
    let mut v1420: u64 = v1419
        .wrapping_add(4954 as u64);
    let mut v1421: u64 = prefix_read_sized::<1>(ctx, v1420);
    let mut v1422: u32 = v1421 as u32;
    let mut v1423: u32 = v1422 & 255u32;
    let mut v1424: u32 = v1423 ^ 50u32;
    let mut v1425: u32 = v1424 << 1 as u64;
    let mut v1426: u32 = v1425 & 110u32;
    let mut v1427: u32 = v1424.wrapping_add(1659651639u32);
    let mut v1428: u32 = v1427.wrapping_sub(v1426);
    let mut v1429: u32 = v1417 ^ 1832652581u32;
    let mut v1430: u32 = v1428 ^ 1659651639u32;
    let mut v1431: u32 = v1429 | v1430;
    let mut v1432: u32 = v1431 << 1 as u64;
    let mut v1433: u32 = v1432 & 10064662u32;
    let mut v1434: u32 = v1431.wrapping_sub(v1433);
    let mut v1435: u32 = v1434 << 8 as u64;
    let mut v1436: u32 = v1435.wrapping_add(3435760384u32);
    let mut v1437: u32 = v1436 ^ 3435760384u32;
    let mut v1438: u32 = v1437 << 1 as u64;
    let mut v1439: u32 = v1438 & 2860646912u32;
    let mut v1440: u32 = v1437.wrapping_add(1430323510u32);
    let mut v1441: u32 = v1440.wrapping_sub(v1439);
    let mut v1442: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551464 as u64);
    let mut v1443: u64 = prefix_read_sized::<8>(ctx, v1442);
    let mut v1444: u64 = v1443
        .wrapping_add(4658 as u64);
    let mut v1445: u64 = prefix_read_sized::<1>(ctx, v1444);
    let mut v1446: u32 = v1445 as u32;
    let mut v1447: u32 = v1446 & 255u32;
    let mut v1448: u32 = v1447 ^ 50u32;
    let mut v1449: u32 = v1448 << 1 as u64;
    let mut v1450: u32 = v1449 & 254u32;
    let mut v1451: u32 = v1448.wrapping_add(232338559u32);
    let mut v1452: u32 = v1451.wrapping_sub(v1450);
    let mut v1453: u32 = v1441 ^ 1430323510u32;
    let mut v1454: u32 = v1452 ^ 232338559u32;
    let mut v1455: u32 = v1453 | v1454;
    let mut v1456: u64 = v1455 as u64;
    let mut v1457: u64 = (*s)
        .v5
        .wrapping_add(18446744073709548616 as u64);
    prefix_write_sized::<8>(ctx, v1457, v1456);
    let mut v1459: u64 = (*s)
        .v1341
        .wrapping_add(5758 as u64);
    let mut v1460: u64 = prefix_read_sized::<1>(ctx, v1459);
    let mut v1461: u32 = v1460 as u32;
    let mut v1462: u32 = v1461 & 255u32;
    let mut v1463: u32 = v1462 ^ 50u32;
    let mut v1464: u32 = v1463 << 1 as u64;
    let mut v1465: u32 = v1464 & 498u32;
    let mut v1466: u32 = v1463.wrapping_sub(v1465);
    let mut v1467: u32 = v1466 << 16 as u64;
    let mut v1468: u32 = v1467.wrapping_add(2079916032u32);
    let mut v1469: u32 = v1468 ^ 2079916032u32;
    let mut v1470: u32 = v1469 << 1 as u64;
    let mut v1471: u32 = v1470 & 618528768u32;
    let mut v1472: u32 = v1469.wrapping_add(309303621u32);
    let mut v1473: u32 = v1472.wrapping_sub(v1471);
    let mut v1474: u64 = prefix_read_sized::<8>(ctx, (*s).v829);
    let mut v1475: u32 = v1474 as u32;
    let mut v1476: u32 = v1475 << 8 as u64;
    let mut v1477: u32 = v1476 ^ 3268518656u32;
    let mut v1478: u64 = v1477 as u64;
    prefix_write_sized::<8>(ctx, (*s).v829, v1478);
    let mut v1480: u32 = v1477 << 1 as u64;
    let mut v1481: u32 = v1480 & 2651529728u32;
    let mut v1482: u32 = v1477.wrapping_add(1325765096u32);
    let mut v1483: u32 = v1482.wrapping_sub(v1481);
    let mut v1484: u32 = v1473 ^ 309303621u32;
    let mut v1485: u32 = v1483 ^ 1325765096u32;
    let mut v1486: u32 = v1484 | v1485;
    let mut v1487: u32 = v1486 << 1 as u64;
    let mut v1488: u32 = v1487 & 3191336754u32;
    let mut v1489: u32 = v1486.wrapping_add(1595668377u32);
    let mut v1490: u32 = v1489.wrapping_sub(v1488);
    let mut v1491: u32 = v1490 ^ 1595668377u32;
    let mut v1492: u32 = (v1491 as u64 | (*s).v986 as u64) as u32;
    let mut v1493: u32 = v1492 << 1 as u64;
    let mut v1494: u32 = v1493 & 4001020u32;
    let mut v1495: u32 = v1492.wrapping_sub(v1494);
    let mut v1496: u32 = v1495 << 8 as u64;
    let mut v1497: u32 = v1496.wrapping_add(2659614208u32);
    let mut v1498: u32 = v1497 ^ 2659614208u32;
    let mut v1499: u32 = v1498 << 1 as u64;
    let mut v1500: u32 = v1499 & 1407145984u32;
    let mut v1501: u32 = v1498.wrapping_add(703573204u32);
    let mut v1502: u32 = v1501.wrapping_sub(v1500);
    let mut v1503: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551520 as u64);
    let mut v1504: u64 = prefix_read_sized::<8>(ctx, v1503);
    let mut v1505: u64 = v1504
        .wrapping_add(243 as u64);
    let mut v1506: u64 = prefix_read_sized::<1>(ctx, v1505);
    let mut v1507: u32 = v1506 as u32;
    let mut v1508: u32 = v1507 & 255u32;
    let mut v1509: u32 = v1508 ^ 50u32;
    let mut v1510: u32 = v1509 << 1 as u64;
    let mut v1511: u32 = v1510 & 118u32;
    let mut v1512: u32 = v1509.wrapping_add(1053827899u32);
    let mut v1513: u32 = v1512.wrapping_sub(v1511);
    let mut v1514: u32 = v1502 ^ 703573204u32;
    let mut v1515: u32 = v1513 ^ 1053827899u32;
    let mut v1516: u32 = v1514 | v1515;
    let mut v1517: u64 = v1516 as u64;
    let mut v1518: u64 = (*s)
        .v5
        .wrapping_add(18446744073709548840 as u64);
    prefix_write_sized::<8>(ctx, v1518, v1517);
    let mut v1520: u64 = (*s)
        .v410
        .wrapping_add(3596 as u64);
    let mut v1521: u64 = prefix_read_sized::<1>(ctx, v1520);
    let mut v1522: u32 = v1521 as u32;
    let mut v1523: u32 = v1522 & 255u32;
    let mut v1524: u32 = v1523 ^ 50u32;
    let mut v1525: u32 = v1524 << 1 as u64;
    let mut v1526: u32 = v1525 & 188u32;
    let mut v1527: u32 = v1524.wrapping_sub(v1526);
    let mut v1528: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551304 as u64);
    let mut v1529: u64 = prefix_read_sized::<8>(ctx, v1528);
    let mut v1530: u64 = v1529
        .wrapping_add(3763 as u64);
    let mut v1531: u64 = prefix_read_sized::<1>(ctx, v1530);
    let mut v1532: u32 = v1531 as u32;
    let mut v1533: u32 = v1532 & 255u32;
    let mut v1534: u32 = v1533 ^ 50u32;
    let mut v1535: u32 = v1534 << 1 as u64;
    let mut v1536: u32 = v1535 & 404u32;
    let mut v1537: u32 = v1534.wrapping_sub(v1536);
    let mut v1538: u32 = v1527 << 16 as u64;
    let mut v1539: u32 = v1538.wrapping_add(4032692224u32);
    let mut v1540: u32 = v1539 ^ 4032692224u32;
    let mut v1541: u32 = v1540 << 1 as u64;
    let mut v1542: u32 = v1541 & 327417856u32;
    let mut v1543: u32 = v1540.wrapping_add(1237452397u32);
    let mut v1544: u32 = v1543.wrapping_sub(v1542);
    let mut v1545: u32 = v1537 << 8 as u64;
    let mut v1546: u32 = v1545.wrapping_add(1237109248u32);
    let mut v1547: u32 = v1546 ^ 1237109248u32;
    let mut v1548: u32 = v1547 << 1 as u64;
    let mut v1549: u32 = v1548 & 1428047872u32;
    let mut v1550: u32 = v1547.wrapping_add(1787765902u32);
    let mut v1551: u32 = v1550.wrapping_sub(v1549);
    let mut v1552: u32 = v1544 ^ 1237452397u32;
    let mut v1553: u32 = v1551 ^ 1787765902u32;
    let mut v1554: u32 = v1553 | v1552;
    let mut v1555: u32 = v1554 << 1 as u64;
    let mut v1556: u32 = v1555 & 3255466646u32;
    let mut v1557: u32 = v1554.wrapping_add(1627733323u32);
    let mut v1558: u32 = v1557.wrapping_sub(v1556);
    let mut v1559: u64 = prefix_read_sized::<8>(ctx, (*s).v699);
    let mut v1560: u32 = v1559 as u32;
    let mut v1561: u32 = v1560 ^ 970182911u32;
    let mut v1562: u64 = prefix_read_sized::<4>(ctx, (*s).v261);
    let mut v1563: u32 = v1562 as u32;
    let mut v1564: u32 = v1563 ^ 380884775u32;
    let mut v1565: u32 = v1564 | v1561;
    let mut v1566: u64 = v1565 as u64;
    prefix_write_sized::<8>(ctx, (*s).v699, v1566);
    let mut v1568: u32 = v1558 ^ 1627733323u32;
    let mut v1569: u32 = v1568 | v1564;
    let mut v1570: u32 = v1569 << 1 as u64;
    let mut v1571: u32 = v1570 & 10782734u32;
    let mut v1572: u32 = v1569.wrapping_sub(v1571);
    let mut v1573: u32 = v1572 << 8 as u64;
    let mut v1574: u32 = v1573.wrapping_add(3527673600u32);
    let mut v1575: u32 = v1574 ^ 3527673600u32;
    let mut v1576: u32 = v1575 << 1 as u64;
    let mut v1577: u32 = v1576 & 4098882560u32;
    let mut v1578: u32 = v1575.wrapping_add(2049441520u32);
    let mut v1579: u32 = v1578.wrapping_sub(v1577);
    let mut v1580: u64 = v1419
        .wrapping_add(4089 as u64);
    let mut v1581: u64 = prefix_read_sized::<1>(ctx, v1580);
    let mut v1582: u32 = v1581 as u32;
    let mut v1583: u32 = v1582 & 255u32;
    let mut v1584: u32 = v1583 ^ 50u32;
    let mut v1585: u32 = v1584 << 1 as u64;
    let mut v1586: u32 = v1585 & 176u32;
    let mut v1587: u32 = v1584.wrapping_add(425816152u32);
    let mut v1588: u32 = v1587.wrapping_sub(v1586);
    let mut v1589: u32 = v1579 ^ 2049441520u32;
    let mut v1590: u32 = v1588 ^ 425816152u32;
    let mut v1591: u32 = v1589 | v1590;
    let mut v1592: u64 = v1591 as u64;
    let mut v1593: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549112 as u64);
    prefix_write_sized::<8>(ctx, v1593, v1592);
    let mut v1595: u64 = (*s)
        .v410
        .wrapping_add(3414 as u64);
    let mut v1596: u64 = prefix_read_sized::<1>(ctx, v1595);
    let mut v1597: u32 = v1596 as u32;
    let mut v1598: u32 = v1597 & 255u32;
    let mut v1599: u32 = v1598 ^ 50u32;
    let mut v1600: u32 = v1599 << 1 as u64;
    let mut v1601: u32 = v1600 & 360u32;
    let mut v1602: u32 = v1599.wrapping_sub(v1601);
    let mut v1603: u32 = v1602 << 8 as u64;
    let mut v1604: u32 = v1603.wrapping_add(4026315776u32);
    let mut v1605: u32 = v1604 ^ 4026315776u32;
    let mut v1606: u32 = v1605 << 1 as u64;
    let mut v1607: u32 = v1606 & 1897753088u32;
    let mut v1608: u32 = v1605.wrapping_add(2022618541u32);
    let mut v1609: u32 = v1608.wrapping_sub(v1607);
    let mut v1610: u64 = v1443
        .wrapping_add(2094 as u64);
    let mut v1611: u64 = prefix_read_sized::<1>(ctx, v1610);
    let mut v1612: u32 = v1611 as u32;
    let mut v1613: u32 = v1612 & 255u32;
    let mut v1614: u32 = v1613 ^ 50u32;
    let mut v1615: u32 = v1613 << 1 as u64;
    let mut v1616: u32 = v1615 & 280u32;
    let mut v1617: u32 = v1614.wrapping_add(2003307148u32);
    let mut v1618: u32 = v1617.wrapping_sub(v1616);
    let mut v1619: u32 = v1609 ^ 2022618541u32;
    let mut v1620: u32 = v1618 ^ 2003307148u32;
    let mut v1621: u32 = v1619 | v1620;
    let mut v1622: u32 = v1621 << 1 as u64;
    let mut v1623: u32 = v1622 & 4370u32;
    let mut v1624: u32 = v1621.wrapping_sub(v1623);
    let mut v1625: u64 = prefix_read_sized::<8>(ctx, (*s).v555);
    let mut v1626: u64 = v1625
        .wrapping_add(4180 as u64);
    let mut v1627: u64 = prefix_read_sized::<1>(ctx, v1626);
    let mut v1628: u32 = v1627 as u32;
    let mut v1629: u32 = v1628 & 255u32;
    let mut v1630: u32 = v1629 ^ 50u32;
    let mut v1631: u32 = v1630 << 1 as u64;
    let mut v1632: u32 = v1631 & 252u32;
    let mut v1633: u32 = v1630.wrapping_sub(v1632);
    let mut v1634: u32 = v1624 << 16 as u64;
    let mut v1635: u32 = v1634.wrapping_add(143196160u32);
    let mut v1636: u32 = v1635 ^ 143196160u32;
    let mut v1637: u32 = v1636 << 1 as u64;
    let mut v1638: u32 = v1637 & 2203058176u32;
    let mut v1639: u32 = v1636.wrapping_add(1101573915u32);
    let mut v1640: u32 = v1639.wrapping_sub(v1638);
    let mut v1641: u32 = v1633 << 8 as u64;
    let mut v1642: u32 = v1641.wrapping_add(867991040u32);
    let mut v1643: u32 = v1642 ^ 867991040u32;
    let mut v1644: u32 = v1643 << 1 as u64;
    let mut v1645: u32 = v1644 & 1813174784u32;
    let mut v1646: u32 = v1643.wrapping_add(1980329416u32);
    let mut v1647: u32 = v1646.wrapping_sub(v1645);
    let mut v1648: u32 = v1640 ^ 1101573915u32;
    let mut v1649: u32 = v1647 ^ 1980329416u32;
    let mut v1650: u32 = v1648 | v1649;
    let mut v1651: u32 = v1650 << 1 as u64;
    let mut v1652: u32 = v1651 & 712676832u32;
    let mut v1653: u32 = v1650.wrapping_add(356338416u32);
    let mut v1654: u32 = v1653.wrapping_sub(v1652);
    let mut v1655: u64 = (*s)
        .v640
        .wrapping_add(706 as u64);
    let mut v1656: u64 = prefix_read_sized::<1>(ctx, v1655);
    let mut v1657: u32 = v1656 as u32;
    let mut v1658: u32 = v1657 & 255u32;
    let mut v1659: u32 = v1658 ^ 50u32;
    let mut v1660: u32 = v1657 << 1 as u64;
    let mut v1661: u32 = v1660 & 130u32;
    let mut v1662: u32 = v1659.wrapping_sub(v1661);
    let mut v1663: u32 = v1662.wrapping_add(1842128961u32);
    let mut v1664: u32 = v1654 ^ 356338416u32;
    let mut v1665: u32 = v1663 ^ 1842128961u32;
    let mut v1666: u32 = v1664 | v1665;
    let mut v1667: u64 = v1666 as u64;
    let mut v1668: u64 = (*s)
        .v5
        .wrapping_add(18446744073709548360 as u64);
    prefix_write_sized::<8>(ctx, v1668, v1667);
    let mut v1670: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551360 as u64);
    let mut v1671: u64 = prefix_read_sized::<8>(ctx, v1670);
    let mut v1672: u64 = v1671
        .wrapping_add(2845 as u64);
    let mut v1673: u64 = prefix_read_sized::<1>(ctx, v1672);
    let mut v1674: u32 = v1673 as u32;
    let mut v1675: u32 = v1674 & 255u32;
    let mut v1676: u32 = v1675 << 16 as u64;
    let mut v1677: u32 = v1676 ^ 3276800u32;
    let mut v1678: u32 = v1675 << 17 as u64;
    let mut v1679: u32 = v1678 & 26869760u32;
    let mut v1680: u32 = (((*s).v1296 as u64) << 8 as u64)
        as u32;
    let mut v1681: u32 = v1680 ^ 3361707520u32;
    let mut v1682: u32 = v1681 << 1 as u64;
    let mut v1683: u32 = v1682 & 976632320u32;
    let mut v1684: u32 = v1681.wrapping_add(488316172u32);
    let mut v1685: u32 = v1684.wrapping_sub(v1683);
    let mut v1686: u32 = v1677.wrapping_sub(v1679);
    let mut v1687: u32 = v1686.wrapping_add(181240310u32);
    let mut v1688: u32 = v1687 ^ 181240310u32;
    let mut v1689: u32 = v1685 ^ 488316172u32;
    let mut v1690: u32 = v1688 | v1689;
    let mut v1691: u32 = v1690 << 1 as u64;
    let mut v1692: u32 = v1691 & 1645283046u32;
    let mut v1693: u32 = v1690.wrapping_add(822641523u32);
    let mut v1694: u32 = v1693.wrapping_sub(v1692);
    let mut v1695: u64 = (*s)
        .v410
        .wrapping_add(2572 as u64);
    let mut v1696: u64 = prefix_read_sized::<1>(ctx, v1695);
    let mut v1697: u32 = v1696 as u32;
    let mut v1698: u32 = v1697 & 255u32;
    let mut v1699: u32 = v1698 ^ 50u32;
    let mut v1700: u32 = v1699 << 1 as u64;
    let mut v1701: u32 = v1700 & 184u32;
    let mut v1702: u32 = v1699.wrapping_add(172577884u32);
    let mut v1703: u32 = v1702.wrapping_sub(v1701);
    let mut v1704: u32 = v1694 ^ 822641523u32;
    let mut v1705: u32 = v1703 ^ 172577884u32;
    let mut v1706: u32 = v1704 | v1705;
    let mut v1707: u32 = v1706 << 1 as u64;
    let mut v1708: u32 = v1707 & 7510760u32;
    let mut v1709: u32 = v1706.wrapping_sub(v1708);
    let mut v1710: u32 = v1709 << 8 as u64;
    let mut v1711: u32 = v1710.wrapping_add(3108860928u32);
    let mut v1712: u32 = v1711 ^ 3108860928u32;
    let mut v1713: u32 = v1712 << 1 as u64;
    let mut v1714: u32 = v1713 & 3023111680u32;
    let mut v1715: u32 = v1712.wrapping_add(1511556010u32);
    let mut v1716: u32 = v1715.wrapping_sub(v1714);
    let mut v1717: u32 = v1716 ^ 1511556010u32;
    let mut v1718: u32 = ((*s).v1311 as u64
        ^ (174014398 as u64)) as u32;
    let mut v1719: u32 = v1717 | v1718;
    let mut v1720: u64 = v1719 as u64;
    let mut v1721: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549128 as u64);
    prefix_write_sized::<8>(ctx, v1721, v1720);
    let mut v1723: u64 = (*s)
        .v410
        .wrapping_add(3672 as u64);
    let mut v1724: u64 = prefix_read_sized::<1>(ctx, v1723);
    let mut v1725: u32 = v1724 as u32;
    let mut v1726: u32 = v1725 & 255u32;
    let mut v1727: u32 = v1726 ^ 50u32;
    let mut v1728: u32 = v1727 << 1 as u64;
    let mut v1729: u32 = v1728 & 58u32;
    let mut v1730: u32 = v1727.wrapping_sub(v1729);
    let mut v1731: u64 = (*s)
        .v640
        .wrapping_add(5705 as u64);
    let mut v1732: u64 = prefix_read_sized::<1>(ctx, v1731);
    let mut v1733: u32 = v1732 as u32;
    let mut v1734: u32 = v1733 & 255u32;
    let mut v1735: u32 = v1734 ^ 50u32;
    let mut v1736: u32 = v1735 << 1 as u64;
    let mut v1737: u32 = v1736 & 40u32;
    let mut v1738: u32 = v1735.wrapping_sub(v1737);
    let mut v1739: u32 = v1730 << 16 as u64;
    let mut v1740: u32 = v1739.wrapping_add(1746731008u32);
    let mut v1741: u32 = v1740 ^ 1746731008u32;
    let mut v1742: u32 = v1741 << 1 as u64;
    let mut v1743: u32 = v1742 & 327286784u32;
    let mut v1744: u32 = v1741.wrapping_add(163699100u32);
    let mut v1745: u32 = v1744.wrapping_sub(v1743);
    let mut v1746: u32 = v1738 << 8 as u64;
    let mut v1747: u32 = v1746.wrapping_add(3318944768u32);
    let mut v1748: u32 = v1747 ^ 3318944768u32;
    let mut v1749: u32 = v1748 << 1 as u64;
    let mut v1750: u32 = v1749 & 1403511296u32;
    let mut v1751: u32 = v1748.wrapping_add(701755777u32);
    let mut v1752: u32 = v1751.wrapping_sub(v1750);
    let mut v1753: u32 = v1745 ^ 163699100u32;
    let mut v1754: u32 = v1752 ^ 701755777u32;
    let mut v1755: u32 = v1754 | v1753;
    let mut v1756: u32 = v1755 << 1 as u64;
    let mut v1757: u32 = v1756 & 404605822u32;
    let mut v1758: u32 = v1755.wrapping_add(202302911u32);
    let mut v1759: u32 = v1758.wrapping_sub(v1757);
    let mut v1760: u64 = v1504
        .wrapping_add(5333 as u64);
    let mut v1761: u64 = prefix_read_sized::<1>(ctx, v1760);
    let mut v1762: u32 = v1761 as u32;
    let mut v1763: u32 = v1762 & 255u32;
    let mut v1764: u32 = v1763 ^ 50u32;
    let mut v1765: u32 = v1764 << 1 as u64;
    let mut v1766: u32 = v1765 & 490u32;
    let mut v1767: u32 = v1764.wrapping_add(2038140917u32);
    let mut v1768: u32 = v1767.wrapping_sub(v1766);
    let mut v1769: u32 = v1759 ^ 202302911u32;
    let mut v1770: u32 = v1768 ^ 2038140917u32;
    let mut v1771: u32 = v1769 | v1770;
    let mut v1772: u32 = v1771 << 1 as u64;
    let mut v1773: u32 = v1772 & 8443058u32;
    let mut v1774: u32 = v1771.wrapping_sub(v1773);
    let mut v1775: u32 = v1774 << 8 as u64;
    let mut v1776: u32 = v1775.wrapping_add(1080711424u32);
    let mut v1777: u32 = v1776 ^ 1080711424u32;
    let mut v1778: u32 = v1777 << 1 as u64;
    let mut v1779: u32 = v1778 & 1332292608u32;
    let mut v1780: u32 = v1777.wrapping_add(666146545u32);
    let mut v1781: u32 = v1780.wrapping_sub(v1779);
    let mut v1782: u64 = v1443
        .wrapping_add(1965 as u64);
    let mut v1783: u64 = prefix_read_sized::<1>(ctx, v1782);
    let mut v1784: u64 = v1783 & (255 as u64);
    let mut v1785: u64 = v1784 ^ (50 as u64);
    let mut v1786: u64 = v1785 << 1 as u64;
    let mut v1787: u64 = v1786 & (90 as u64);
    let mut v1788: u64 = v1785.wrapping_sub(v1787);
    let mut v1789: u32 = v1788 as u32;
    let mut v1790: u32 = v1789.wrapping_add(1845115437u32);
    let mut v1791: u32 = v1781 ^ 666146545u32;
    let mut v1792: u32 = v1790 ^ 1845115437u32;
    let mut v1793: u32 = v1791 | v1792;
    let mut v1794: u64 = v1793 as u64;
    let mut v1795: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551368 as u64);
    let mut v1796: u64 = prefix_read_sized::<8>(ctx, v1795);
    let mut v1797: u64 = v1796
        .wrapping_add(2223 as u64);
    let mut v1798: u64 = prefix_read_sized::<1>(ctx, v1797);
    let mut v1799: u32 = v1798 as u32;
    let mut v1800: u32 = v1799 & 255u32;
    let mut v1801: u32 = v1800 ^ 50u32;
    let mut v1802: u32 = v1801 << 1 as u64;
    let mut v1803: u32 = v1802 & 424u32;
    let mut v1804: u32 = v1801.wrapping_add(1088245972u32);
    let mut v1805: u32 = v1804.wrapping_sub(v1803);
    let mut v1806: u32 = v1805 ^ 1088245972u32;
    let mut v1807: u32 = v1806 | v1619;
    let mut v1808: u32 = v1807 << 1 as u64;
    let mut v1809: u32 = v1808 & 15144u32;
    let mut v1810: u32 = v1807.wrapping_sub(v1809);
    let mut v1811: u64 = (*s)
        .v1163
        .wrapping_add(4036 as u64);
    let mut v1812: u64 = prefix_read_sized::<1>(ctx, v1811);
    let mut v1813: u32 = v1812 as u32;
    let mut v1814: u32 = v1813 & 255u32;
    let mut v1815: u32 = v1814 ^ 50u32;
    let mut v1816: u32 = v1815 << 1 as u64;
    let mut v1817: u32 = v1816 & 112u32;
    let mut v1818: u32 = v1815.wrapping_sub(v1817);
    let mut v1819: u32 = v1810 << 16 as u64;
    let mut v1820: u32 = v1819.wrapping_add(496238592u32);
    let mut v1821: u32 = v1820 ^ 496238592u32;
    let mut v1822: u32 = v1821 << 1 as u64;
    let mut v1823: u32 = v1822 & 11403264u32;
    let mut v1824: u32 = v1821.wrapping_add(5751901u32);
    let mut v1825: u32 = v1824.wrapping_sub(v1823);
    let mut v1826: u32 = v1818 << 8 as u64;
    let mut v1827: u32 = v1826.wrapping_add(4190451712u32);
    let mut v1828: u32 = v1827 ^ 4190451712u32;
    let mut v1829: u32 = v1828 << 1 as u64;
    let mut v1830: u32 = v1829 & 1972898304u32;
    let mut v1831: u32 = v1828.wrapping_add(2060191030u32);
    let mut v1832: u32 = v1831.wrapping_sub(v1830);
    let mut v1833: u32 = v1825 ^ 5751901u32;
    let mut v1834: u32 = v1832 ^ 2060191030u32;
    let mut v1835: u32 = v1833 | v1834;
    let mut v1836: u32 = v1835 << 1 as u64;
    let mut v1837: u32 = v1836 & 2159243774u32;
    let mut v1838: u32 = v1835.wrapping_add(1079621887u32);
    let mut v1839: u32 = v1838.wrapping_sub(v1837);
    let mut v1840: u64 = prefix_read_sized::<8>(ctx, (*s).v611);
    let mut v1841: u64 = v1840
        .wrapping_add(4271 as u64);
    let mut v1842: u64 = prefix_read_sized::<1>(ctx, v1841);
    let mut v1843: u64 = v1842 & (255 as u64);
    let mut v1844: u64 = v1843 ^ (50 as u64);
    let mut v1845: u64 = v1844 << 1 as u64;
    let mut v1846: u64 = v1845 & (356 as u64);
    let mut v1847: u64 = v1844.wrapping_sub(v1846);
    let mut v1848: u32 = v1847 as u32;
    let mut v1849: u32 = v1848.wrapping_add(1338224818u32);
    let mut v1850: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551376 as u64);
    let mut v1851: u64 = prefix_read_sized::<8>(ctx, v1850);
    let mut v1852: u64 = v1851
        .wrapping_add(3543 as u64);
    let mut v1853: u64 = prefix_read_sized::<1>(ctx, v1852);
    let mut v1854: u32 = v1853 as u32;
    let mut v1855: u32 = v1854 & 255u32;
    let mut v1856: u32 = v1855 ^ 50u32;
    let mut v1857: u32 = v1856 << 1 as u64;
    let mut v1858: u32 = v1857 & 404u32;
    let mut v1859: u32 = v1856.wrapping_sub(v1858);
    let mut v1860: u32 = v1859 << 16 as u64;
    let mut v1861: u32 = v1860.wrapping_add(4241096704u32);
    let mut v1862: u32 = v1861 ^ 4241096704u32;
    let mut v1863: u32 = v1862 << 1 as u64;
    let mut v1864: u32 = v1863 & 1772748800u32;
    let mut v1865: u32 = v1862.wrapping_add(886424576u32);
    let mut v1866: u32 = v1865.wrapping_sub(v1864);
    let mut v1867: u64 = prefix_read_sized::<8>(ctx, (*s).v869);
    let mut v1868: u64 = v1867
        .wrapping_add(2921 as u64);
    let mut v1869: u64 = prefix_read_sized::<1>(ctx, v1868);
    let mut v1870: u32 = v1869 as u32;
    let mut v1871: u32 = v1870 & 255u32;
    let mut v1872: u32 = v1871 ^ 50u32;
    let mut v1873: u32 = v1872 << 8 as u64;
    let mut v1874: u32 = v1872 << 9 as u64;
    let mut v1875: u32 = v1874 & 115712u32;
    let mut v1876: u32 = v1873.wrapping_add(1217716838u32);
    let mut v1877: u32 = v1876.wrapping_sub(v1875);
    let mut v1878: u32 = v1866 ^ 886424576u32;
    let mut v1879: u32 = v1877 ^ 1217716838u32;
    let mut v1880: u32 = v1878 | v1879;
    let mut v1881: u32 = v1880 << 1 as u64;
    let mut v1882: u32 = v1881 & 1134898948u32;
    let mut v1883: u32 = v1880.wrapping_add(567449474u32);
    let mut v1884: u32 = v1883.wrapping_sub(v1882);
    let mut v1885: u32 = v1884 ^ 567449474u32;
    let mut v1886: u32 = ((*s).v716 as u64
        ^ (1220225542 as u64)) as u32;
    let mut v1887: u32 = v1885 | v1886;
    let mut v1888: u32 = v1887 << 1 as u64;
    let mut v1889: u32 = v1888 & 8953156u32;
    let mut v1890: u32 = v1887.wrapping_sub(v1889);
    let mut v1891: u32 = v1890 << 8 as u64;
    let mut v1892: u32 = v1891.wrapping_add(1146003968u32);
    let mut v1893: u32 = v1892 ^ 1146003968u32;
    let mut v1894: u32 = v1893 << 1 as u64;
    let mut v1895: u32 = v1894 & 3243419136u32;
    let mut v1896: u32 = v1893.wrapping_add(1621709623u32);
    let mut v1897: u32 = v1896.wrapping_sub(v1895);
    let mut v1898: u64 = (*s)
        .v1163
        .wrapping_add(5538 as u64);
    let mut v1899: u64 = prefix_read_sized::<1>(ctx, v1898);
    let mut v1900: u32 = v1899 as u32;
    let mut v1901: u32 = v1900 & 255u32;
    let mut v1902: u32 = v1901 ^ 50u32;
    let mut v1903: u32 = v1902 << 1 as u64;
    let mut v1904: u32 = v1903 & 458u32;
    let mut v1905: u32 = v1902.wrapping_add(1765728997u32);
    let mut v1906: u32 = v1905.wrapping_sub(v1904);
    let mut v1907: u32 = v1897 ^ 1621709623u32;
    let mut v1908: u32 = v1906 ^ 1765728997u32;
    let mut v1909: u32 = v1907 | v1908;
    let mut v1910: u64 = v1909 as u64;
    let mut v1911: u64 = (*s)
        .v5
        .wrapping_add(18446744073709548256 as u64);
    prefix_write_sized::<8>(ctx, v1911, v1910);
    let mut v1913: u64 = (*s)
        .v1341
        .wrapping_add(2883 as u64);
    let mut v1914: u64 = prefix_read_sized::<1>(ctx, v1913);
    let mut v1915: u32 = v1914 as u32;
    let mut v1916: u32 = v1915 & 255u32;
    let mut v1917: u32 = v1916 ^ 50u32;
    let mut v1918: u32 = v1916 << 1 as u64;
    let mut v1919: u32 = v1918 & 16u32;
    let mut v1920: u32 = v1917.wrapping_sub(v1919);
    let mut v1921: u32 = v1920 << 16 as u64;
    let mut v1922: u32 = v1921.wrapping_add(3959947264u32);
    let mut v1923: u32 = v1922 ^ 3959947264u32;
    let mut v1924: u32 = v1923 << 1 as u64;
    let mut v1925: u32 = v1924 & 258736128u32;
    let mut v1926: u32 = v1923.wrapping_add(1203132343u32);
    let mut v1927: u32 = v1926.wrapping_sub(v1925);
    let mut v1928: u32 = v1480 & 1954938368u32;
    let mut v1929: u64 = prefix_read_sized::<8>(ctx, (*s).v829);
    let mut v1930: u32 = v1929 as u32;
    let mut v1931: u32 = v1930.wrapping_sub(v1928);
    let mut v1932: u32 = v1931.wrapping_add(977469316u32);
    let mut v1933: u32 = v1927 ^ 1203132343u32;
    let mut v1934: u32 = v1932 ^ 977469316u32;
    let mut v1935: u32 = v1933 | v1934;
    let mut v1936: u32 = v1935 << 1 as u64;
    let mut v1937: u32 = v1936 & 1869746662u32;
    let mut v1938: u32 = v1935.wrapping_add(934873331u32);
    let mut v1939: u32 = v1938.wrapping_sub(v1937);
    let mut v1940: u64 = (*s)
        .v5
        .wrapping_add(18446744073709550880 as u64);
    let mut v1941: u64 = prefix_read_sized::<8>(ctx, v1940);
    let mut v1942: u64 = v1941
        .wrapping_add(3247 as u64);
    let mut v1943: u64 = prefix_read_sized::<1>(ctx, v1942);
    let mut v1944: u32 = v1943 as u32;
    let mut v1945: u32 = v1944 & 255u32;
    let mut v1946: u32 = v1945 ^ 50u32;
    let mut v1947: u32 = v1946 << 1 as u64;
    let mut v1948: u32 = v1947 & 224u32;
    let mut v1949: u32 = v1946.wrapping_add(833320560u32);
    let mut v1950: u32 = v1949.wrapping_sub(v1948);
    let mut v1951: u32 = v1939 ^ 934873331u32;
    let mut v1952: u32 = v1950 ^ 833320560u32;
    let mut v1953: u32 = v1951 | v1952;
    let mut v1954: u32 = v1953 << 1 as u64;
    let mut v1955: u32 = v1954 & 11908170u32;
    let mut v1956: u32 = v1953.wrapping_sub(v1955);
    let mut v1957: u32 = v1956 << 8 as u64;
    let mut v1958: u32 = v1957.wrapping_add(3671729408u32);
    let mut v1959: u32 = v1958 ^ 3671729408u32;
    let mut v1960: u32 = v1959 << 1 as u64;
    let mut v1961: u32 = v1960 & 2228253184u32;
    let mut v1962: u32 = v1959.wrapping_add(1114126801u32);
    let mut v1963: u32 = v1962.wrapping_sub(v1961);
    let mut v1964: u64 = prefix_read_sized::<8>(ctx, (*s).v483);
    let mut v1965: u64 = v1964
        .wrapping_add(190 as u64);
    let mut v1966: u64 = prefix_read_sized::<1>(ctx, v1965);
    let mut v1967: u32 = v1966 as u32;
    let mut v1968: u32 = v1967 & 255u32;
    let mut v1969: u32 = v1968 ^ 50u32;
    let mut v1970: u32 = v1969 << 1 as u64;
    let mut v1971: u32 = v1970 & 246u32;
    let mut v1972: u32 = v1969.wrapping_add(1814342523u32);
    let mut v1973: u32 = v1972.wrapping_sub(v1971);
    let mut v1974: u32 = v1963 ^ 1114126801u32;
    let mut v1975: u32 = v1973 ^ 1814342523u32;
    let mut v1976: u32 = v1974 | v1975;
    let mut v1977: u64 = v1976 as u64;
    let mut v1978: u64 = (*s)
        .v5
        .wrapping_add(18446744073709548368 as u64);
    prefix_write_sized::<8>(ctx, v1978, v1977);
    let mut v1980: u64 = prefix_read_sized::<8>(ctx, (*s).v900);
    let mut v1981: u64 = v1980
        .wrapping_add(577 as u64);
    let mut v1982: u64 = prefix_read_sized::<1>(ctx, v1981);
    let mut v1983: u32 = v1982 as u32;
    let mut v1984: u32 = v1983 & 255u32;
    let mut v1985: u32 = v1984 ^ 50u32;
    let mut v1986: u32 = v1985 << 1 as u64;
    let mut v1987: u32 = v1986 & 64u32;
    let mut v1988: u32 = v1985.wrapping_add(1270672416u32);
    let mut v1989: u32 = v1988.wrapping_sub(v1987);
    let mut v1990: u32 = v1989 ^ 1270672416u32;
    let mut v1991: u64 = prefix_read_sized::<4>(ctx, (*s).v247);
    let mut v1992: u32 = v1991 as u32;
    let mut v1993: u32 = v1990 | v1992;
    let mut v1994: u32 = v1993 << 1 as u64;
    let mut v1995: u32 = v1994 & 9622u32;
    let mut v1996: u32 = v1993.wrapping_sub(v1995);
    let mut v1997: u64 = v1504
        .wrapping_add(5007 as u64);
    let mut v1998: u64 = prefix_read_sized::<1>(ctx, v1997);
    let mut v1999: u32 = v1998 as u32;
    let mut v2000: u32 = v1999 & 255u32;
    let mut v2001: u32 = v2000 ^ 50u32;
    let mut v2002: u32 = v2000 << 1 as u64;
    let mut v2003: u32 = v2002 & 18u32;
    let mut v2004: u32 = v2001.wrapping_sub(v2003);
    let mut v2005: u32 = v1996 << 16 as u64;
    let mut v2006: u32 = v2005.wrapping_add(2462777344u32);
    let mut v2007: u32 = v2006 ^ 2462777344u32;
    let mut v2008: u32 = v2007 << 1 as u64;
    let mut v2009: u32 = v2008 & 1990852608u32;
    let mut v2010: u32 = v2007.wrapping_add(995486957u32);
    let mut v2011: u32 = v2010.wrapping_sub(v2009);
    let mut v2012: u32 = v2004 << 8 as u64;
    let mut v2013: u32 = v2012.wrapping_add(1449462016u32);
    let mut v2014: u32 = v2013 ^ 1449462016u32;
    let mut v2015: u32 = v2014 << 1 as u64;
    let mut v2016: u32 = v2015 & 412486656u32;
    let mut v2017: u32 = v2014.wrapping_add(1279985337u32);
    let mut v2018: u32 = v2017.wrapping_sub(v2016);
    let mut v2019: u32 = v2011 ^ 995486957u32;
    let mut v2020: u32 = v2018 ^ 1279985337u32;
    let mut v2021: u32 = v2019 | v2020;
    let mut v2022: u32 = v2021 << 1 as u64;
    let mut v2023: u32 = v2022 & 2565382360u32;
    let mut v2024: u32 = v2021.wrapping_add(1282691180u32);
    let mut v2025: u32 = v2024.wrapping_sub(v2023);
    let mut v2026: u64 = v1504
        .wrapping_add(1912 as u64);
    let mut v2027: u64 = prefix_read_sized::<1>(ctx, v2026);
    let mut v2028: u32 = v2027 as u32;
    let mut v2029: u32 = v2028 & 255u32;
    let mut v2030: u32 = v2029 ^ 50u32;
    let mut v2031: u32 = v2025 ^ 1282691180u32;
    let mut v2032: u32 = v2031 | v2030;
    let mut v2033: u64 = v2032 as u64;
    let mut v2034: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549016 as u64);
    prefix_write_sized::<8>(ctx, v2034, v2033);
    let mut v2036: u64 = (*s)
        .v410
        .wrapping_add(3103 as u64);
    let mut v2037: u64 = prefix_read_sized::<1>(ctx, v2036);
    let mut v2038: u32 = v2037 as u32;
    let mut v2039: u32 = v2038 & 255u32;
    let mut v2040: u32 = v2039 ^ 50u32;
    let mut v2041: u32 = v2040 << 1 as u64;
    let mut v2042: u32 = v2041 & 164u32;
    let mut v2043: u32 = v2040.wrapping_sub(v2042);
    let mut v2044: u64 = v1964
        .wrapping_add(5318 as u64);
    let mut v2045: u64 = prefix_read_sized::<1>(ctx, v2044);
    let mut v2046: u32 = v2045 as u32;
    let mut v2047: u32 = v2046 & 255u32;
    let mut v2048: u32 = v2047 ^ 50u32;
    let mut v2049: u32 = v2048 << 1 as u64;
    let mut v2050: u32 = v2049 & 78u32;
    let mut v2051: u32 = v2048.wrapping_sub(v2050);
    let mut v2052: u32 = v2043 << 16 as u64;
    let mut v2053: u32 = v2052.wrapping_add(475136000u32);
    let mut v2054: u32 = v2053 ^ 475136000u32;
    let mut v2055: u32 = v2054 << 1 as u64;
    let mut v2056: u32 = v2055 & 1719533568u32;
    let mut v2057: u32 = v2054.wrapping_add(1933543048u32);
    let mut v2058: u32 = v2057.wrapping_sub(v2056);
    let mut v2059: u32 = v2051 << 8 as u64;
    let mut v2060: u32 = v2059.wrapping_add(1514088192u32);
    let mut v2061: u32 = v2060 ^ 1514088192u32;
    let mut v2062: u32 = v2061 << 1 as u64;
    let mut v2063: u32 = v2062 & 847709184u32;
    let mut v2064: u32 = v2061.wrapping_add(1497596425u32);
    let mut v2065: u32 = v2064.wrapping_sub(v2063);
    let mut v2066: u32 = v2058 ^ 1933543048u32;
    let mut v2067: u32 = v2065 ^ 1497596425u32;
    let mut v2068: u32 = v2067 | v2066;
    let mut v2069: u32 = v2068 << 1 as u64;
    let mut v2070: u32 = v2069 & 99870962u32;
    let mut v2071: u32 = v2068.wrapping_add(49935481u32);
    let mut v2072: u32 = v2071.wrapping_sub(v2070);
    let mut v2073: u64 = v1840
        .wrapping_add(4491 as u64);
    let mut v2074: u64 = prefix_read_sized::<1>(ctx, v2073);
    let mut v2075: u64 = v2074 & (255 as u64);
    let mut v2076: u64 = v2075 ^ (50 as u64);
    let mut v2077: u64 = v2076 << 1 as u64;
    let mut v2078: u64 = v2077 & (362 as u64);
    let mut v2079: u64 = v2076.wrapping_sub(v2078);
    let mut v2080: u32 = v2079 as u32;
    let mut v2081: u32 = v2080.wrapping_add(838709685u32);
    let mut v2082: u32 = v2072 ^ 49935481u32;
    let mut v2083: u32 = v2081 ^ 838709685u32;
    let mut v2084: u32 = v2082 | v2083;
    let mut v2085: u32 = v2084 << 1 as u64;
    let mut v2086: u32 = v2085 & 9058124u32;
    let mut v2087: u32 = v2084.wrapping_sub(v2086);
    let mut v2088: u32 = v2087 << 8 as u64;
    let mut v2089: u32 = v2088.wrapping_add(3306923520u32);
    let mut v2090: u32 = v2089 ^ 3306923520u32;
    let mut v2091: u32 = v2090 << 1 as u64;
    let mut v2092: u32 = v2091 & 688671232u32;
    let mut v2093: u32 = v2090.wrapping_add(344335837u32);
    let mut v2094: u32 = v2093.wrapping_sub(v2092);
    let mut v2095: u64 = prefix_read_sized::<8>(ctx, (*s).v477);
    let mut v2096: u64 = v2095
        .wrapping_add(5993 as u64);
    let mut v2097: u64 = prefix_read_sized::<1>(ctx, v2096);
    let mut v2098: u64 = v2097 & (255 as u64);
    let mut v2099: u64 = v2098 ^ (50 as u64);
    let mut v2100: u64 = v2099 << 1 as u64;
    let mut v2101: u64 = v2100 & (416 as u64);
    let mut v2102: u64 = v2099.wrapping_sub(v2101);
    let mut v2103: u32 = v2102 as u32;
    let mut v2104: u32 = v2103.wrapping_add(1784667600u32);
    let mut v2105: u32 = v2094 ^ 344335837u32;
    let mut v2106: u32 = v2104 ^ 1784667600u32;
    let mut v2107: u32 = v2105 | v2106;
    let mut v2108: u64 = v2107 as u64;
    let mut v2109: u64 = (*s)
        .v1163
        .wrapping_add(4256 as u64);
    let mut v2110: u64 = prefix_read_sized::<1>(ctx, v2109);
    let mut v2111: u32 = v2110 as u32;
    let mut v2112: u32 = v2111 & 255u32;
    let mut v2113: u32 = v2112 ^ 50u32;
    let mut v2114: u32 = v2113 << 1 as u64;
    let mut v2115: u32 = v2114 & 464u32;
    let mut v2116: u32 = v2113.wrapping_sub(v2115);
    let mut v2117: u64 = prefix_read_sized::<8>(ctx, (*s).v667);
    let mut v2118: u64 = v2117
        .wrapping_add(5591 as u64);
    let mut v2119: u64 = prefix_read_sized::<1>(ctx, v2118);
    let mut v2120: u32 = v2119 as u32;
    let mut v2121: u32 = v2120 & 255u32;
    let mut v2122: u32 = v2121 ^ 50u32;
    let mut v2123: u32 = v2122 << 1 as u64;
    let mut v2124: u32 = v2123 & 252u32;
    let mut v2125: u32 = v2122.wrapping_sub(v2124);
    let mut v2126: u32 = v2116 << 16 as u64;
    let mut v2127: u32 = v2126.wrapping_add(3471310848u32);
    let mut v2128: u32 = v2127 ^ 3471310848u32;
    let mut v2129: u32 = v2128 << 1 as u64;
    let mut v2130: u32 = v2129 & 780795904u32;
    let mut v2131: u32 = v2128.wrapping_add(390450455u32);
    let mut v2132: u32 = v2131.wrapping_sub(v2130);
    let mut v2133: u32 = v2125 << 8 as u64;
    let mut v2134: u32 = v2133.wrapping_add(2692054528u32);
    let mut v2135: u32 = v2134 ^ 2692054528u32;
    let mut v2136: u32 = v2135 << 1 as u64;
    let mut v2137: u32 = v2136 & 666555392u32;
    let mut v2138: u32 = v2135.wrapping_add(333277731u32);
    let mut v2139: u32 = v2138.wrapping_sub(v2137);
    let mut v2140: u32 = v2132 ^ 390450455u32;
    let mut v2141: u32 = v2139 ^ 333277731u32;
    let mut v2142: u32 = v2141 | v2140;
    let mut v2143: u32 = v2142 << 1 as u64;
    let mut v2144: u32 = v2143 & 1346571846u32;
    let mut v2145: u32 = v2142.wrapping_add(1747027747u32);
    let mut v2146: u32 = v2145.wrapping_sub(v2144);
    let mut v2147: u64 = (*s)
        .v1163
        .wrapping_add(1161 as u64);
    let mut v2148: u64 = prefix_read_sized::<1>(ctx, v2147);
    let mut v2149: u32 = v2148 as u32;
    let mut v2150: u32 = v2149 & 255u32;
    let mut v2151: u32 = v2150 ^ 50u32;
    let mut v2152: u32 = v2151 << 1 as u64;
    let mut v2153: u32 = v2152 & 398u32;
    let mut v2154: u32 = v2151.wrapping_add(692668871u32);
    let mut v2155: u32 = v2154.wrapping_sub(v2153);
    let mut v2156: u32 = v2146 ^ 1747027747u32;
    let mut v2157: u32 = v2155 ^ 692668871u32;
    let mut v2158: u32 = v2156 | v2157;
    let mut v2159: u32 = v2158 << 1 as u64;
    let mut v2160: u32 = v2159 & 10868034u32;
    let mut v2161: u32 = v2158.wrapping_sub(v2160);
    let mut v2162: u32 = v2161 << 8 as u64;
    let mut v2163: u32 = v2162.wrapping_add(3538592000u32);
    let mut v2164: u32 = v2163 ^ 3538592000u32;
    let mut v2165: u32 = v2164 << 1 as u64;
    let mut v2166: u32 = v2165 & 2209714688u32;
    let mut v2167: u32 = v2164.wrapping_add(1104857593u32);
    let mut v2168: u32 = v2167.wrapping_sub(v2166);
    let mut v2169: u64 = v1964
        .wrapping_add(3452 as u64);
    let mut v2170: u64 = prefix_read_sized::<1>(ctx, v2169);
    let mut v2171: u32 = v2170 as u32;
    let mut v2172: u32 = v2171 & 255u32;
    let mut v2173: u32 = v2172 ^ 50u32;
    let mut v2174: u32 = v2173 << 1 as u64;
    let mut v2175: u32 = v2174 & 182u32;
    let mut v2176: u32 = v2173.wrapping_add(2036441179u32);
    let mut v2177: u32 = v2176.wrapping_sub(v2175);
    let mut v2178: u32 = v2168 ^ 1104857593u32;
    let mut v2179: u32 = v2177 ^ 2036441179u32;
    let mut v2180: u32 = v2178 | v2179;
    let mut v2181: u64 = v2180 as u64;
    let mut v2182: u64 = v1964
        .wrapping_add(668 as u64);
    let mut v2183: u64 = prefix_read_sized::<1>(ctx, v2182);
    let mut v2184: u32 = v2183 as u32;
    let mut v2185: u32 = v2184 & 255u32;
    let mut v2186: u32 = v2185 ^ 50u32;
    let mut v2187: u32 = v2186 << 1 as u64;
    let mut v2188: u32 = v2187 & 300u32;
    let mut v2189: u32 = v2186.wrapping_sub(v2188);
    let mut v2190: u64 = (*s)
        .v410
        .wrapping_add(5500 as u64);
    let mut v2191: u64 = prefix_read_sized::<1>(ctx, v2190);
    let mut v2192: u32 = v2191 as u32;
    let mut v2193: u32 = v2192 & 255u32;
    let mut v2194: u32 = v2193 ^ 50u32;
    let mut v2195: u32 = v2194 << 1 as u64;
    let mut v2196: u32 = v2195 & 372u32;
    let mut v2197: u32 = v2194.wrapping_sub(v2196);
    let mut v2198: u32 = v2189 << 16 as u64;
    let mut v2199: u32 = v2198.wrapping_add(2325086208u32);
    let mut v2200: u32 = v2199 ^ 2325086208u32;
    let mut v2201: u32 = v2200 << 1 as u64;
    let mut v2202: u32 = v2201 & 1976172544u32;
    let mut v2203: u32 = v2200.wrapping_add(988096318u32);
    let mut v2204: u32 = v2203.wrapping_sub(v2202);
    let mut v2205: u32 = v2197 << 8 as u64;
    let mut v2206: u32 = v2205.wrapping_add(3149576704u32);
    let mut v2207: u32 = v2206 ^ 3149576704u32;
    let mut v2208: u32 = v2207 << 1 as u64;
    let mut v2209: u32 = v2208 & 617694208u32;
    let mut v2210: u32 = v2207.wrapping_add(1382589014u32);
    let mut v2211: u32 = v2210.wrapping_sub(v2209);
    let mut v2212: u32 = v2204 ^ 988096318u32;
    let mut v2213: u32 = v2211 ^ 1382589014u32;
    let mut v2214: u32 = v2213 | v2212;
    let mut v2215: u32 = v2214 << 1 as u64;
    let mut v2216: u32 = v2215 & 1252455130u32;
    let mut v2217: u32 = v2214.wrapping_add(1699969389u32);
    let mut v2218: u32 = v2217.wrapping_sub(v2216);
    let mut v2219: u32 = v2218 ^ 1699969389u32;
    let mut v2220: u32 = v2219 | v2083;
    let mut v2221: u32 = v2220 << 1 as u64;
    let mut v2222: u32 = v2221 & 13568144u32;
    let mut v2223: u32 = v2220.wrapping_sub(v2222);
    let mut v2224: u32 = v2223 << 8 as u64;
    let mut v2225: u32 = v2224.wrapping_add(1736722432u32);
    let mut v2226: u32 = v2225 ^ 1736722432u32;
    let mut v2227: u32 = v2226 << 1 as u64;
    let mut v2228: u32 = v2227 & 1347794944u32;
    let mut v2229: u32 = v2226.wrapping_add(673897671u32);
    let mut v2230: u32 = v2229.wrapping_sub(v2228);
    let mut v2231: u64 = v1867
        .wrapping_add(5265 as u64);
    let mut v2232: u64 = prefix_read_sized::<1>(ctx, v2231);
    let mut v2233: u32 = v2232 as u32;
    let mut v2234: u32 = v2233 & 255u32;
    let mut v2235: u32 = v2234 ^ 50u32;
    let mut v2236: u32 = v2235 << 1 as u64;
    let mut v2237: u32 = v2236 & 216u32;
    let mut v2238: u32 = v2235.wrapping_add(1934181228u32);
    let mut v2239: u32 = v2238.wrapping_sub(v2237);
    let mut v2240: u32 = v2230 ^ 673897671u32;
    let mut v2241: u32 = v2239 ^ 1934181228u32;
    let mut v2242: u32 = v2240 | v2241;
    let mut v2243: u64 = v2242 as u64;
    let mut v2244: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551384 as u64);
    let mut v2245: u64 = prefix_read_sized::<8>(ctx, v2244);
    let mut v2246: u64 = v2245
        .wrapping_add(4734 as u64);
    let mut v2247: u64 = prefix_read_sized::<1>(ctx, v2246);
    let mut v2248: u32 = v2247 as u32;
    let mut v2249: u32 = v2248 & 255u32;
    let mut v2250: u32 = v2249 ^ 50u32;
    let mut v2251: u32 = v2250 << 1 as u64;
    let mut v2252: u32 = v2251 & 178u32;
    let mut v2253: u32 = v2250.wrapping_sub(v2252);
    let mut v2254: u64 = (*s)
        .v5
        .wrapping_add(18446744073709550920 as u64);
    let mut v2255: u64 = prefix_read_sized::<8>(ctx, v2254);
    let mut v2256: u64 = v2255
        .wrapping_add(1950 as u64);
    let mut v2257: u64 = prefix_read_sized::<1>(ctx, v2256);
    let mut v2258: u32 = v2257 as u32;
    let mut v2259: u32 = v2258 & 255u32;
    let mut v2260: u32 = v2259 ^ 50u32;
    let mut v2261: u32 = v2260 << 1 as u64;
    let mut v2262: u32 = v2261 & 470u32;
    let mut v2263: u32 = v2260.wrapping_sub(v2262);
    let mut v2264: u32 = v2263 << 16 as u64;
    let mut v2265: u32 = v2264.wrapping_add(82509824u32);
    let mut v2266: u32 = v2265 ^ 82509824u32;
    let mut v2267: u32 = v2266 << 1 as u64;
    let mut v2268: u32 = v2267 & 484179968u32;
    let mut v2269: u32 = v2266.wrapping_add(242106853u32);
    let mut v2270: u32 = v2269.wrapping_sub(v2268);
    let mut v2271: u32 = v2253 << 8 as u64;
    let mut v2272: u32 = v2271.wrapping_add(648763648u32);
    let mut v2273: u32 = v2272 ^ 648763648u32;
    let mut v2274: u32 = v2273 << 1 as u64;
    let mut v2275: u32 = v2274 & 2055755776u32;
    let mut v2276: u32 = v2273.wrapping_add(2101619884u32);
    let mut v2277: u32 = v2276.wrapping_sub(v2275);
    let mut v2278: u32 = v2270 ^ 242106853u32;
    let mut v2279: u32 = v2277 ^ 2101619884u32;
    let mut v2280: u32 = v2278 | v2279;
    let mut v2281: u32 = v2280 << 1 as u64;
    let mut v2282: u32 = v2281 & 1083081058u32;
    let mut v2283: u32 = v2280.wrapping_add(1615282353u32);
    let mut v2284: u32 = v2283.wrapping_sub(v2282);
    let mut v2285: u64 = prefix_read_sized::<8>(ctx, (*s).v555);
    let mut v2286: u64 = v2285
        .wrapping_add(5978 as u64);
    let mut v2287: u64 = prefix_read_sized::<1>(ctx, v2286);
    let mut v2288: u32 = v2287 as u32;
    let mut v2289: u32 = v2288 & 255u32;
    let mut v2290: u32 = v2289 ^ 50u32;
    let mut v2291: u32 = v2290 << 1 as u64;
    let mut v2292: u32 = v2291 & 286u32;
    let mut v2293: u32 = v2290.wrapping_add(718969999u32);
    let mut v2294: u32 = v2293.wrapping_sub(v2292);
    let mut v2295: u32 = v2284 ^ 1615282353u32;
    let mut v2296: u32 = v2294 ^ 718969999u32;
    let mut v2297: u32 = v2295 | v2296;
    let mut v2298: u32 = v2297 << 1 as u64;
    let mut v2299: u32 = v2298 & 8175798u32;
    let mut v2300: u32 = v2297.wrapping_sub(v2299);
    let mut v2301: u32 = v2300 << 8 as u64;
    let mut v2302: u32 = v2301.wrapping_add(3193985792u32);
    let mut v2303: u32 = v2302 ^ 3193985792u32;
    let mut v2304: u32 = v2303 << 1 as u64;
    let mut v2305: u32 = v2304 & 937777152u32;
    let mut v2306: u32 = v2303.wrapping_add(468888748u32);
    let mut v2307: u32 = v2306.wrapping_sub(v2305);
    let mut v2308: u32 = v1839 ^ 1079621887u32;
    let mut v2309: u32 = v1849 ^ 1338224818u32;
    let mut v2310: u32 = v2308 | v2309;
    let mut v2311: u64 = v2310 as u64;
    let mut v2312: u32 = v2307 ^ 468888748u32;
    let mut v2313: u32 = v2312 | v2309;
    let mut v2314: u64 = v2313 as u64;
    let mut v2315: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551352 as u64);
    let mut v2316: u64 = prefix_read_sized::<8>(ctx, v2315);
    let mut v2317: u32 = v2316 as u32;
    let mut v2318: u64 = v2316 << 32 as u64;
    let mut v2319: u64 = (*s)
        .p1
        .wrapping_add(29520 as u64);
    let mut v2320: u64 = (v2318 as i64 >> 30 as u64)
        as u64;
    let mut v2321: u64 = v2320.wrapping_add(v2319);
    let mut v2322: u64 = prefix_read_sized::<4>(ctx, v2321);
    let mut v2323: u64 = v2322 << 32 as u64;
    let mut v2324: u64 = (v2323 as i64 >> 32 as u64)
        as u64;
    let mut v2325: u64 = (*s)
        .p1
        .wrapping_add(3076312 as u64);
    let mut v2326: u64 = v2325.wrapping_add(v2324);
    let mut v2327: u32 = v2317.wrapping_add(6u32);
    let mut v2328: u8 = ((v2317
        > 4294967289 as u64 as u32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v2329: u32 = v2317 ^ 4294967295u32;
    let mut v2330: u32 = v2327 & v2329;
    let mut v2331: u8 = ((v2327 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v2332: u8 = v2327 as u8;
    let mut v2333: u8 = (v2332 as u64 >> 4 as u64)
        as u8;
    let mut v2334: u8 = v2333 ^ v2332;
    let mut v2335: u8 = (v2334 as u64 >> 2 as u64)
        as u8;
    let mut v2336: u8 = v2335 ^ v2334;
    let mut v2337: u8 = (v2336 as u64 >> 1 as u64)
        as u8;
    let mut v2338: u8 = v2337 ^ v2336;
    let mut v2339: u64 = v2327 as u64;
    let mut v2340: u64 = prefix_read_sized::<8>(ctx, (*s).v259);
    let mut v2341: u64 = v2340 << 1 as u64;
    let mut v2342: u64 = v2341 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v50, v2342);
    let mut v2344: u64 = prefix_read_sized::<8>(ctx, (*s).v336);
    let mut v2345: u64 = v2344 << 1 as u64;
    let mut v2346: u64 = v2345 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v57, v2346);
    let mut v2348: u64 = prefix_read_sized::<8>(ctx, (*s).v395);
    let mut v2349: u64 = v2348 << 1 as u64;
    let mut v2350: u64 = v2349 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v64, v2350);
    let mut v2352: u64 = prefix_read_sized::<8>(ctx, (*s).v475);
    let mut v2353: u64 = v2352 << 1 as u64;
    let mut v2354: u64 = v2353 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v71, v2354);
    let mut v2356: u64 = prefix_read_sized::<8>(ctx, (*s).v542);
    let mut v2357: u64 = v2356 << 1 as u64;
    let mut v2358: u64 = v2357 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v78, v2358);
    let mut v2360: u64 = prefix_read_sized::<8>(ctx, (*s).v633);
    let mut v2361: u64 = v2360 << 1 as u64;
    let mut v2362: u64 = v2361 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v85, v2362);
    let mut v2364: u64 = prefix_read_sized::<8>(ctx, (*s).v699);
    let mut v2365: u64 = v2364 << 1 as u64;
    let mut v2366: u64 = v2365 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v92, v2366);
    let mut v2368: u64 = prefix_read_sized::<8>(ctx, (*s).v780);
    let mut v2369: u64 = v2368 << 1 as u64;
    let mut v2370: u64 = v2369 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v99, v2370);
    let mut v2372: u64 = prefix_read_sized::<8>(ctx, (*s).v859);
    let mut v2373: u64 = v2372 << 1 as u64;
    let mut v2374: u64 = v2373 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v106, v2374);
    let mut v2376: u64 = prefix_read_sized::<8>(ctx, (*s).v937);
    let mut v2377: u64 = v2376 << 1 as u64;
    let mut v2378: u64 = v2377 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v113, v2378);
    let mut v2380: u64 = prefix_read_sized::<8>(ctx, (*s).v1011);
    let mut v2381: u64 = v2380 << 1 as u64;
    let mut v2382: u64 = v2381 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v120, v2382);
    let mut v2384: u64 = prefix_read_sized::<8>(ctx, (*s).v1085);
    let mut v2385: u64 = v2384 << 1 as u64;
    let mut v2386: u64 = v2385 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v127, v2386);
    let mut v2388: u64 = prefix_read_sized::<8>(ctx, (*s).v1161);
    let mut v2389: u64 = v2388 << 1 as u64;
    let mut v2390: u64 = v2389 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v134, v2390);
    let mut v2392: u64 = prefix_read_sized::<8>(ctx, (*s).v1226);
    let mut v2393: u64 = v2392 << 1 as u64;
    let mut v2394: u64 = v2393 & (4294967294 as u64);
    let mut v2395: u64 = prefix_read_sized::<8>(ctx, (*s).v1301);
    let mut v2396: u64 = v2395 << 1 as u64;
    let mut v2397: u64 = v2396 & (4294967294 as u64);
    let mut v2398: u64 = (*s)
        .v5
        .wrapping_add(18446744073709541648 as u64);
    prefix_write_sized::<8>(ctx, v2398, v2397);
    let mut v2400: u64 = prefix_read_sized::<8>(ctx, (*s).v1379);
    let mut v2401: u64 = v2400 << 1 as u64;
    let mut v2402: u64 = v2401 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v141, v2402);
    let mut v2404: u64 = prefix_read_sized::<8>(ctx, v1457);
    let mut v2405: u64 = v2404 << 1 as u64;
    let mut v2406: u64 = v2405 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v148, v2406);
    let mut v2408: u64 = prefix_read_sized::<8>(ctx, v1518);
    let mut v2409: u64 = v2408 << 1 as u64;
    let mut v2410: u64 = v2409 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v155, v2410);
    let mut v2412: u64 = prefix_read_sized::<8>(ctx, v1593);
    let mut v2413: u64 = v2412 << 1 as u64;
    let mut v2414: u64 = v2413 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v162, v2414);
    let mut v2416: u64 = prefix_read_sized::<8>(ctx, v1668);
    let mut v2417: u64 = v2416 << 1 as u64;
    let mut v2418: u64 = v2417 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v169, v2418);
    let mut v2420: u64 = prefix_read_sized::<8>(ctx, v1721);
    let mut v2421: u64 = v2420 << 1 as u64;
    let mut v2422: u64 = v2421 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v176, v2422);
    let mut v2424: u32 = v1793 << 1 as u64;
    let mut v2425: u64 = v2424 as u64;
    prefix_write_sized::<4>(ctx, (*s).v183, v2425);
    let mut v2427: u64 = (*s)
        .v5
        .wrapping_add(18446744073709544344 as u64);
    prefix_write_sized::<8>(ctx, v2427, v2311);
    let mut v2429: u32 = v2310 << 1 as u64;
    let mut v2430: u64 = v2429 as u64;
    prefix_write_sized::<4>(ctx, (*s).v190, v2430);
    let mut v2432: u64 = prefix_read_sized::<8>(ctx, v1911);
    let mut v2433: u64 = v2432 << 1 as u64;
    let mut v2434: u64 = v2433 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v226, v2434);
    let mut v2436: u64 = prefix_read_sized::<8>(ctx, v1978);
    let mut v2437: u64 = v2436 << 1 as u64;
    let mut v2438: u64 = v2437 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v324, v2438);
    let mut v2440: u64 = prefix_read_sized::<8>(ctx, v2034);
    let mut v2441: u64 = v2440 << 1 as u64;
    let mut v2442: u64 = v2441 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v261, v2442);
    let mut v2444: u64 = (*s)
        .v5
        .wrapping_add(18446744073709544360 as u64);
    prefix_write_sized::<8>(ctx, v2444, v2108);
    let mut v2446: u32 = v2107 << 1 as u64;
    let mut v2447: u64 = v2446 as u64;
    prefix_write_sized::<4>(ctx, (*s).v247, v2447);
    let mut v2449: u64 = (*s)
        .v5
        .wrapping_add(18446744073709544280 as u64);
    prefix_write_sized::<8>(ctx, v2449, v2181);
    let mut v2451: u32 = v2180 << 1 as u64;
    let mut v2452: u64 = v2451 as u64;
    prefix_write_sized::<4>(ctx, (*s).v829, v2452);
    let mut v2454: u64 = (*s)
        .v5
        .wrapping_add(18446744073709544272 as u64);
    prefix_write_sized::<8>(ctx, v2454, v2243);
    let mut v2456: u32 = v2242 << 1 as u64;
    let mut v2457: u64 = v2456 as u64;
    prefix_write_sized::<4>(ctx, v2315, v2457);
    let mut v2459: u64 = (*s)
        .v5
        .wrapping_add(18446744073709544352 as u64);
    prefix_write_sized::<8>(ctx, v2459, v2314);
    let mut v2461: u32 = v2313 << 1 as u64;
    let mut v2462: u64 = v2461 as u64;
    let mut v2463: u64 = (*s)
        .p1
        .wrapping_add(3085152 as u64);
    *(*s).p0 = 893462763 as u64;
    *(*s).v0 = v2339;
    *(*s).v312 = v2314;
    *(*s).v2 = v2319;
    *(*s).v311 = v2326;
    *(*s).v310 = v2243;
    *(*s).v4 = (*s).v5;
    *(*s).v6 = (*s).v7;
    *(*s).v8 = v2108;
    *(*s).v10 = v1794;
    *(*s).v12 = v2394;
    *(*s).v14 = v2463;
    *(*s).v16 = v2392;
    *(*s).v18 = v2360;
    *(*s).v309 = v2462;
    *(*s).v308 = v2364;
    let mut v2480: u8 = v2338 << 2 as u64;
    let mut v2481: u8 = v2480 & 4u8;
    let mut v2482: u8 = v2328;
    let mut v2483: u8 = v2481 | v2482;
    let mut v2484: u8 = v2483 ^ 4u8;
    let mut v2485: u64 = v2484 as u64;
    let mut v2486: u64 = (if v2331 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v2487: u32 = (v2327 as u64 >> 24 as u64)
        as u32;
    let mut v2488: u32 = v2487 & 128u32;
    let mut v2489: u64 = v2488 as u64;
    let mut v2490: u32 = (v2330 as u64 >> 20 as u64)
        as u32;
    let mut v2491: u32 = v2490 & 2048u32;
    let mut v2492: u64 = v2491 as u64;
    let mut v2493: u64 = v2486 | v2489;
    let mut v2494: u64 = v2493 | v2492;
    let mut v2495: u64 = v2494 | v2485;
    *(*s).v307 = v2495;
    *(*s).v306 = 2245 as u64;
    let mut v2498: u64 = v2326.wrapping_sub((*s).p1);
    (*s).result = v2498;
    return 0xffffffff as u32;
}
