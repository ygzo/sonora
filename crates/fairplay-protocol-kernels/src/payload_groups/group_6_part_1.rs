#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_3ddd70_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_3ddd70_chunk_1(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3ddd70_state,
) -> u32 {
    let mut v1438: u32 = (*s).v1433 << 1 as u64;
    let mut v1439: u32 = v1438 & 2482958334u32;
    let mut v1440: u32 = (*s).v1434.wrapping_add(1246233089u32);
    let mut v1441: u32 = v1440.wrapping_add((*s).v1436);
    let mut v1442: u32 = v1441.wrapping_add((*s).v1437);
    let mut v1443: u32 = v1442.wrapping_sub(v1439);
    let mut v1444: u32 = v1443 << 1 as u64;
    let mut v1445: u32 = v1444 & 1211180066u32;
    let mut v1446: u32 = (*s).v1338.wrapping_add(2590942837u32);
    let mut v1447: u32 = (v1446 as u64 >> 8 as u64)
        as u32;
    let mut v1448: u32 = v1446 ^ v1447;
    let mut v1449: u32 = v1448 ^ 1344073144u32;
    let mut v1450: u64 = temari_payload_read_sized::<4>(ctx, (*s).v878);
    let mut v1451: u32 = v1450 as u32;
    let mut v1452: u32 = v1449.wrapping_add(v1451);
    let mut v1453: u32 = v1452 ^ 3183204431u32;
    let mut v1454: u32 = v1452 << 1 as u64;
    let mut v1455: u32 = v1454 & 2071441566u32;
    let mut v1456: u32 = v1455.wrapping_add(v1453);
    let mut v1457: u32 = v1456.wrapping_mul(3619756859u32);
    let mut v1458: u32 = v1457.wrapping_add(156618955u32);
    let mut v1459: u32 = (v1458 as u64 >> 16 as u64)
        as u32;
    let mut v1460: u32 = v1459 ^ 2584224316u32;
    let mut v1461: u32 = (v1458 as u64 >> 15 as u64)
        as u32;
    let mut v1462: u32 = v1461 & 113542u32;
    let mut v1463: u32 = v1460.wrapping_add(v1457);
    let mut v1464: u32 = v1463.wrapping_sub(v1462);
    let mut v1465: u32 = v1464.wrapping_add(1867361935u32);
    let mut v1466: u32 = (v1465 as u64 >> 8 as u64)
        as u32;
    let mut v1467: u32 = v1466 ^ 1207025151u32;
    (*s).v1468 = (*s)
        .v6
        .wrapping_add(18446744073709551512 as u64);
    let mut v1469: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1468);
    let mut v1470: u32 = v1469 as u32;
    let mut v1471: u32 = v1470 ^ 263903346u32;
    let mut v1472: u32 = v1458.wrapping_add(v1471);
    let mut v1473: u32 = v1472 ^ 4026531769u32;
    let mut v1474: u32 = v1473.wrapping_sub(v1457);
    let mut v1475: u32 = v1472 << 1 as u64;
    let mut v1476: u32 = v1475 & 3758096242u32;
    let mut v1477: u32 = v1476.wrapping_add(v1474);
    let mut v1478: u32 = v1477 << 1 as u64;
    let mut v1479: u32 = v1478.wrapping_add(223633144u32);
    let mut v1480: u32 = v1479 & 527806692u32;
    let mut v1481: u32 = (v1465 as u64 >> 7 as u64)
        as u32;
    let mut v1482: u32 = v1481 & 31685630u32;
    let mut v1483: u32 = (*s).v1200.wrapping_add(660336784u32);
    let mut v1484: u32 = v1483.wrapping_add(v1464);
    let mut v1485: u32 = v1484.wrapping_add(v1467);
    let mut v1486: u32 = v1485.wrapping_add(v1482);
    let mut v1487: u32 = v1486 ^ 3488611231u32;
    let mut v1488: u32 = v1486 << 1 as u64;
    let mut v1489: u32 = v1488 & 2682255166u32;
    let mut v1490: u32 = v1489.wrapping_add(v1487);
    let mut v1491: u32 = v1490.wrapping_mul(2185472802u32);
    let mut v1492: u32 = v1491.wrapping_add(2087739362u32);
    let mut v1493: u32 = v1492 & 2556857616u32;
    let mut v1494: u32 = v1490.wrapping_mul(3240220049u32);
    let mut v1495: u32 = v1494.wrapping_sub(v1493);
    (*s).v1496 = (*s)
        .v6
        .wrapping_add(18446744073709551224 as u64);
    let mut v1497: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1496);
    let mut v1498: u32 = v1497 as u32;
    let mut v1499: u32 = v1498 ^ 1850990899u32;
    let mut v1500: u32 = v1499.wrapping_sub(v1490);
    let mut v1501: u32 = v1500.wrapping_add(3488611231u32);
    let mut v1502: u32 = v1501 ^ 1073709055u32;
    let mut v1503: u32 = v1501 << 1 as u64;
    let mut v1504: u32 = v1503 & 2147418110u32;
    let mut v1505: u32 = v1495.wrapping_add(2322298489u32);
    let mut v1506: u32 = v1505 ^ 3016538487u32;
    let mut v1507: u32 = v1502.wrapping_add(3221258242u32);
    let mut v1508: u32 = v1507.wrapping_add(v1504);
    let mut v1509: u32 = v1508.wrapping_add(v1506);
    let mut v1510: u32 = v1509 ^ 1574924415u32;
    let mut v1511: u32 = v1510.wrapping_add(v1490);
    let mut v1512: u32 = v1509 << 1 as u64;
    let mut v1513: u32 = v1512 & 3149848830u32;
    let mut v1514: u32 = v1511.wrapping_add(v1513);
    let mut v1515: u32 = v1514 << 1 as u64;
    let mut v1516: u32 = v1515.wrapping_add(2757830596u32);
    let mut v1517: u32 = v1516 & 4035270680u32;
    let mut v1518: u32 = v1514.wrapping_sub(v1517);
    let mut v1519: u32 = v1518.wrapping_add(1249066990u32);
    let mut v1520: u32 = v1505 ^ 1278428808u32;
    let mut v1521: u32 = v1519 ^ 2017635340u32;
    let mut v1522: u32 = v1521 & v1520;
    let mut v1523: u32 = v1522 << 1 as u64;
    let mut v1524: u32 = v1523 & 1164008028u32;
    let mut v1525: u32 = v1522.wrapping_sub(v1524);
    let mut v1526: u32 = v1525 << 1 as u64;
    let mut v1527: u32 = v1526.wrapping_add(1164008028u32);
    let mut v1528: u32 = v1527 ^ 3940065701u32;
    let mut v1529: u32 = v1505 ^ v1519;
    let mut v1530: u32 = v1529 ^ 879880836u32;
    let mut v1531: u32 = v1527 << 1 as u64;
    let mut v1532: u32 = v1531 & 1601435632u32;
    let mut v1533: u32 = v1532 ^ 172143792u32;
    let mut v1534: u32 = v1530.wrapping_add(1346765831u32);
    let mut v1535: u32 = v1534.wrapping_add(v1528);
    let mut v1536: u32 = v1535.wrapping_add(v1533);
    let mut v1537: u32 = v1536 << 1 as u64;
    let mut v1538: u32 = v1537 & 3701981798u32;
    (*s).v1539 = (*s)
        .v6
        .wrapping_add(18446744073709551312 as u64);
    let mut v1540: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1539);
    let mut v1541: u32 = v1540 as u32;
    let mut v1542: u32 = v1541 ^ 690688331u32;
    let mut v1543: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1091);
    let mut v1544: u32 = v1543 as u32;
    let mut v1545: u32 = v1544 ^ 574186419u32;
    let mut v1546: u32 = v1545 & v1542;
    let mut v1547: u32 = v1546 << 1 as u64;
    let mut v1548: u32 = v1547 & 518225424u32;
    let mut v1549: u32 = v1546.wrapping_sub(v1548);
    let mut v1550: u32 = v1549 << 1 as u64;
    let mut v1551: u32 = v1550.wrapping_add(518225424u32);
    let mut v1552: u32 = v1551 ^ 2010908130u32;
    let mut v1553: u32 = v1541 ^ v1544;
    let mut v1554: u32 = v1553 ^ 185758456u32;
    let mut v1555: u32 = v1549 << 2 as u64;
    let mut v1556: u32 = v1555.wrapping_add(1036450848u32);
    let mut v1557: u32 = v1556 & 3531536356u32;
    let mut v1558: u32 = v1557 ^ 273085472u32;
    let mut v1559: u32 = v1554.wrapping_add(2529199118u32);
    let mut v1560: u32 = v1559.wrapping_add(v1552);
    let mut v1561: u32 = v1560.wrapping_add(v1558);
    let mut v1562: u32 = v1561 ^ 2681859962u32;
    let mut v1563: u32 = v1544 ^ 3720780876u32;
    let mut v1564: u32 = v1562.wrapping_add(v1563);
    let mut v1565: u32 = v1561 << 1 as u64;
    let mut v1566: u32 = v1565 & 1068752628u32;
    let mut v1567: u32 = v1564.wrapping_add(v1566);
    let mut v1568: u32 = v1567 << 1 as u64;
    let mut v1569: u32 = v1568.wrapping_add(1078731022u32);
    let mut v1570: u32 = v1569 & 1381376662u32;
    let mut v1571: u32 = (*s).v1100 ^ 1953254884u32;
    (*s).v1572 = (*s)
        .v6
        .wrapping_add(18446744073709551440 as u64);
    let mut v1573: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1572);
    let mut v1574: u32 = v1573 as u32;
    let mut v1575: u32 = v1574 ^ 323463300u32;
    let mut v1576: u32 = v1571 & v1575;
    let mut v1577: u32 = v1576 << 1 as u64;
    let mut v1578: u32 = v1577 & 275461020u32;
    let mut v1579: u32 = v1576.wrapping_sub(v1578);
    let mut v1580: u32 = v1579 << 1 as u64;
    let mut v1581: u32 = v1580.wrapping_add(275461020u32);
    let mut v1582: u32 = v1581 ^ 4003781731u32;
    let mut v1583: u32 = (*s).v1100 ^ v1574;
    let mut v1584: u32 = v1583 ^ 1730930016u32;
    let mut v1585: u32 = v1579 << 2 as u64;
    let mut v1586: u32 = v1585.wrapping_add(550922040u32);
    let mut v1587: u32 = v1586 & 4255113212u32;
    let mut v1588: u32 = v1587 ^ 546719544u32;
    let mut v1589: u32 = v1584.wrapping_add(19927041u32);
    let mut v1590: u32 = v1589.wrapping_add(v1582);
    let mut v1591: u32 = v1590.wrapping_add(v1588);
    let mut v1592: u32 = ((*s).v1100 as u64 >> 16 as u64)
        as u32;
    let mut v1593: u32 = v1592 ^ 1610452155u32;
    let mut v1594: u32 = ((*s).v1100 as u64 >> 15 as u64)
        as u32;
    let mut v1595: u32 = v1594 & 127406u32;
    let mut v1596: u32 = v1595 ^ 57480u32;
    let mut v1597: u32 = v1571.wrapping_add(2684487465u32);
    let mut v1598: u32 = v1597.wrapping_add(v1593);
    let mut v1599: u32 = v1598.wrapping_add(v1596);
    let mut v1600: u32 = v1599 << 1 as u64;
    let mut v1601: u32 = v1600 & 2717109714u32;
    let mut v1602: u32 = v1599.wrapping_sub(v1601);
    let mut v1603: u32 = v1591 ^ 1743486751u32;
    let mut v1604: u32 = (*s).v1100 ^ 2341712411u32;
    let mut v1605: u32 = v1603.wrapping_add(v1604);
    let mut v1606: u32 = v1591 << 1 as u64;
    let mut v1607: u32 = v1606 & 3486973502u32;
    let mut v1608: u32 = v1605.wrapping_add(v1607);
    let mut v1609: u32 = v1608 << 1 as u64;
    let mut v1610: u32 = v1609.wrapping_add(807993796u32);
    let mut v1611: u32 = v1610 & 646926600u32;
    let mut v1612: u32 = v1602.wrapping_add(1358554857u32);
    let mut v1613: u32 = (v1612 as u64 >> 8 as u64)
        as u32;
    let mut v1614: u32 = v1612 ^ v1613;
    let mut v1615: u32 = v1614 ^ 1353260815u32;
    let mut v1616: u32 = v1615.wrapping_add(v1451);
    let mut v1617: u32 = v1616 ^ 4278189050u32;
    let mut v1618: u32 = v1616 << 1 as u64;
    let mut v1619: u32 = v1618 & 4261410804u32;
    let mut v1620: u32 = v1619.wrapping_add(v1617);
    let mut v1621: u32 = v1620.wrapping_mul(3619756859u32);
    let mut v1622: u32 = v1620.wrapping_mul(2944546422u32);
    let mut v1623: u32 = v1622.wrapping_add(2615615172u32);
    let mut v1624: u32 = v1623 & 2894891592u32;
    let mut v1625: u32 = v1621.wrapping_sub(v1624);
    let mut v1626: u32 = v1625.wrapping_add(2755253382u32);
    let mut v1627: u32 = v1626 ^ 1447445796u32;
    let mut v1628: u64 = v1627 as u64;
    let mut v1629: u64 = v1628 << 1 as u64;
    let mut v1630: u64 = v1629 & (8552119454 as u64);
    let mut v1631: u64 = v1628
        ^ (8070377586504465999 as u64);
    let mut v1632: u64 = v1630.wrapping_add(v1631);
    let mut v1633: u32 = (v1626 as u64 >> 16 as u64)
        as u32;
    let mut v1634: u32 = v1633 ^ 22086u32;
    let mut v1635: u64 = v1634 as u64;
    let mut v1636: u64 = v1635
        ^ (11691429845174593158 as u64);
    let mut v1637: u64 = v1632.wrapping_add(v1636);
    let mut v1638: u32 = v1634 << 1 as u64;
    let mut v1639: u32 = v1638 & 111346u32;
    let mut v1640: u64 = v1639 as u64;
    let mut v1641: u64 = v1637.wrapping_sub(v1640);
    let mut v1642: u64 = temari_payload_read_sized::<4>(ctx, (*s).v969);
    let mut v1643: u64 = v1642 & (4294967295 as u64);
    let mut v1644: u64 = v1643 ^ (187663251 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v969, v1644);
    let mut v1646: u64 = temari_payload_read_sized::<8>(ctx, (*s).v920);
    let mut v1647: u64 = v1646
        .wrapping_add(2152982325 as u64);
    let mut v1648: u64 = v1647 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v920, v1648);
    let mut v1650: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1013);
    let mut v1651: u64 = v1650
        ^ (16032603566868725615 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1013, v1651);
    let mut v1653: u32 = (*s).v1343.wrapping_add(3849152719u32);
    let mut v1654: u32 = v1653.wrapping_sub((*s).v1346);
    let mut v1655: u64 = v1654 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1496, v1655);
    let mut v1657: u32 = (*s).v1397 ^ (*s).v1394;
    let mut v1658: u32 = v1657 ^ 150910161u32;
    let mut v1659: u32 = v1658 << 1 as u64;
    let mut v1660: u32 = v1659 & 590420640u32;
    let mut v1661: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1411);
    let mut v1662: u64 = v1661
        .wrapping_add(693362237 as u64);
    let mut v1663: u64 = v1662 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1411, v1663);
    let mut v1665: u32 = v1443.wrapping_add(605590033u32);
    let mut v1666: u32 = v1665.wrapping_sub(v1445);
    let mut v1667: u64 = v1666 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1157, v1667);
    let mut v1669: u32 = v1477.wrapping_add(375719918u32);
    let mut v1670: u32 = v1669.wrapping_sub(v1480);
    let mut v1671: u64 = v1670 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v866, v1671);
    let mut v1673: u32 = v1536.wrapping_add(1850990899u32);
    let mut v1674: u32 = v1673.wrapping_sub(v1538);
    let mut v1675: u64 = v1674 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v878, v1675);
    let mut v1677: u32 = v1567.wrapping_add(2303795666u32);
    let mut v1678: u32 = v1677.wrapping_sub(v1570);
    let mut v1679: u64 = v1678 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1539, v1679);
    let mut v1681: u32 = v1608.wrapping_add(2874943846u32);
    let mut v1682: u32 = v1681.wrapping_sub(v1611);
    let mut v1683: u64 = v1682 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1572, v1683);
    let mut v1685: u32 = v1626 | 3264319651u32;
    let mut v1686: u32 = v1685 ^ 2579446495u32;
    let mut v1687: u32 = v1685 << 1 as u64;
    let mut v1688: u32 = v1687 & 468910006u32;
    let mut v1689: u32 = v1688 ^ 142641664u32;
    let mut v1690: u32 = v1626 ^ 1797794424u32;
    let mut v1691: u32 = v1690.wrapping_add(1u32);
    let mut v1692: u32 = v1691 ^ 3814308142u32;
    let mut v1693: u32 = v1658.wrapping_sub(v1660);
    let mut v1694: u32 = v1693.wrapping_add(295210320u32);
    let mut v1695: u64 = v1694 as u64;
    let mut v1696: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550616 as u64);
    temari_payload_write_sized::<4>(ctx, v1696, v1695);
    let mut v1698: u32 = v1641 as u32;
    let mut v1699: u32 = v1698.wrapping_add(3944241963u32);
    let mut v1700: u32 = v1699 << 1 as u64;
    let mut v1701: u32 = v1700 & 2113929100u32;
    let mut v1702: u32 = v1699 ^ 1056964550u32;
    let mut v1703: u32 = v1701.wrapping_add(v1702);
    let mut v1704: u32 = v1703.wrapping_add(4285436160u32);
    let mut v1705: u8 = ((v1641
        == (1315063357969507541 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1706: u32 = (if v1705 as i32 != 0 {
        1047433414 as u64
    } else {
        v1704 as u64
    }) as u32;
    (*s).v1707 = (*s)
        .v6
        .wrapping_add(18446744073709551192 as u64);
    let mut v1708: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1707);
    let mut v1709: u32 = v1708 as u32;
    let mut v1710: u32 = v1709 ^ 1850990899u32;
    let mut v1711: u32 = v1703.wrapping_add(3238002746u32);
    let mut v1712: u32 = v1711.wrapping_add(v1710);
    let mut v1713: u32 = v1691 << 1 as u64;
    let mut v1714: u32 = v1713 & 3333648988u32;
    let mut v1715: u32 = v1686.wrapping_add(2393687799u32);
    let mut v1716: u32 = v1715.wrapping_add(v1692);
    let mut v1717: u32 = v1716.wrapping_add(v1714);
    let mut v1718: u32 = v1717.wrapping_add(v1689);
    let mut v1719: u32 = v1626 ^ 2847521499u32;
    let mut v1720: u32 = v1718 & v1719;
    let mut v1721: u32 = v1720 << 1 as u64;
    let mut v1722: u32 = v1721 & 140847848u32;
    let mut v1723: u32 = v1720.wrapping_add(70423924u32);
    let mut v1724: u32 = v1723.wrapping_sub(v1722);
    (*s).v1725 = (*s)
        .v6
        .wrapping_add(18446744073709551064 as u64);
    let mut v1726: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1725);
    let mut v1727: u32 = v1726 as u32;
    let mut v1728: u32 = v1712 ^ 1302290330u32;
    let mut v1729: u32 = v1728.wrapping_sub(v1706);
    let mut v1730: u32 = v1712 << 1 as u64;
    let mut v1731: u32 = v1730 & 2604580660u32;
    let mut v1732: u32 = v1731.wrapping_add(v1729);
    let mut v1733: u32 = v1732 << 1 as u64;
    let mut v1734: u32 = v1733.wrapping_add(3785253464u32);
    let mut v1735: u32 = v1734 & 3701981798u32;
    let mut v1736: u32 = v1706.wrapping_add(3247533882u32);
    let mut v1737: u64 = temari_payload_read_sized::<4>(ctx, (*s).v973);
    let mut v1738: u32 = v1737 as u32;
    let mut v1739: u32 = (v1736 as u64 >> 8 as u64)
        as u32;
    let mut v1740: u32 = v1739 ^ 4258443130u32;
    let mut v1741: u32 = (v1736 as u64 >> 7 as u64)
        as u32;
    let mut v1742: u32 = v1741 & 27614964u32;
    let mut v1743: u32 = v1738.wrapping_add(3284058048u32);
    let mut v1744: u32 = v1743.wrapping_add(v1706);
    let mut v1745: u32 = v1744.wrapping_add(v1740);
    let mut v1746: u32 = v1745.wrapping_add(v1742);
    let mut v1747: u32 = v1746 ^ 1266409305u32;
    let mut v1748: u32 = v1746 << 1 as u64;
    let mut v1749: u32 = v1748 & 2532818610u32;
    let mut v1750: u32 = v1749.wrapping_add(v1747);
    let mut v1751: u32 = v1750.wrapping_mul(2185472802u32);
    let mut v1752: u32 = v1751.wrapping_add(2500911918u32);
    let mut v1753: u32 = v1752 & 4168374532u32;
    let mut v1754: u32 = v1750.wrapping_mul(3240220049u32);
    let mut v1755: u32 = v1754.wrapping_sub(v1753);
    let mut v1756: u32 = v1755.wrapping_add(3334643225u32);
    let mut v1757: u32 = (v1756 as u64 >> 16 as u64)
        as u32;
    let mut v1758: u32 = v1757 ^ v1756;
    (*s).v1759 = (*s)
        .v6
        .wrapping_add(18446744073709551528 as u64);
    let mut v1760: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1759);
    let mut v1761: u32 = v1760 as u32;
    let mut v1762: u32 = v1761 ^ 538473845u32;
    let mut v1763: u32 = v1752.wrapping_add(v1762);
    let mut v1764: u32 = v1750.wrapping_mul(2109494494u32);
    let mut v1765: u32 = v1763 ^ 2109603831u32;
    let mut v1766: u32 = v1763 << 1 as u64;
    let mut v1767: u32 = v1766 & 4219207662u32;
    let mut v1768: u32 = v1764.wrapping_add(3062594208u32);
    let mut v1769: u32 = v1768.wrapping_add(v1765);
    let mut v1770: u32 = v1769.wrapping_add(v1767);
    let mut v1771: u32 = v1770 << 1 as u64;
    let mut v1772: u32 = v1771.wrapping_add(1833649270u32);
    let mut v1773: u32 = v1772 & 1076947690u32;
    let mut v1774: u32 = v1770.wrapping_sub(v1773);
    let mut v1775: u32 = (v1758 as u64 >> 8 as u64)
        as u32;
    let mut v1776: u32 = v1775 ^ 4278376324u32;
    let mut v1777: u32 = v1758 ^ 2084196536u32;
    let mut v1778: u32 = v1776.wrapping_add(v1777);
    let mut v1779: u32 = (v1758 as u64 >> 7 as u64)
        as u32;
    let mut v1780: u32 = v1779 & 16636840u32;
    let mut v1781: u32 = v1780 ^ 16273568u32;
    let mut v1782: u32 = v1778.wrapping_add(v1781);
    let mut v1783: u32 = v1782 << 1 as u64;
    let mut v1784: u32 = v1783.wrapping_add(16917592u32);
    let mut v1785: u32 = v1784 & 1613798522u32;
    let mut v1786: u32 = v1782.wrapping_add(815358057u32);
    let mut v1787: u32 = v1786.wrapping_sub(v1785);
    let mut v1788: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1276);
    let mut v1789: u32 = v1788 as u32;
    let mut v1790: u32 = v1789 & 742867912u32;
    let mut v1791: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1281);
    let mut v1792: u32 = v1791 as u32;
    let mut v1793: u32 = v1792.wrapping_sub(v1790);
    let mut v1794: u32 = v1793.wrapping_add(371433956u32);
    (*s).v1795 = (*s)
        .v6
        .wrapping_add(18446744073709551200 as u64);
    let mut v1796: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1795);
    let mut v1797: u64 = v1796 & (4294967295 as u64);
    let mut v1798: u64 = v1797 << 1 as u64;
    let mut v1799: u64 = v1798 & (8044136446 as u64);
    let mut v1800: u64 = v1799 ^ (1277297048 as u64);
    let mut v1801: u64 = v1797
        ^ (4016891836532195123 as u64);
    let mut v1802: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1013);
    let mut v1803: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1289);
    let mut v1804: u64 = v1801.wrapping_add(v1802);
    let mut v1805: u64 = v1804.wrapping_add(v1803);
    let mut v1806: u64 = v1805.wrapping_add(v1800);
    (*s).v1807 = (*s)
        .v6
        .wrapping_add(18446744073709550768 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1807, v1806);
    let mut v1809: u32 = v1794 ^ v1787;
    let mut v1810: u32 = v1809 ^ 641462233u32;
    (*s).v1811 = (*s)
        .v6
        .wrapping_add(18446744073709551080 as u64);
    let mut v1812: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1811);
    let mut v1813: u32 = v1812 as u32;
    let mut v1814: u32 = v1813.wrapping_add(2578527313u32);
    let mut v1815: u32 = v1814.wrapping_add(v1810);
    let mut v1816: u32 = v1658 & 1u32;
    let mut v1817: u32 = 1509042767u32.wrapping_sub(v1816);
    let mut v1818: u32 = v1817 ^ 2389994317u32;
    let mut v1819: u32 = v1818 << 1 as u64;
    let mut v1820: u32 = v1819 & 2366111746u32;
    let mut v1821: u32 = v1818.wrapping_sub(v1820);
    let mut v1822: u32 = v1694 ^ 295210320u32;
    (*s).v1823 = (*s)
        .v6
        .wrapping_add(18446744073709551416 as u64);
    let mut v1824: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1823);
    let mut v1825: u32 = v1824 as u32;
    let mut v1826: u32 = v1825.wrapping_add(4231581262u32);
    let mut v1827: u32 = v1826.wrapping_add(v1822);
    let mut v1828: u32 = v1724 ^ v1727;
    let mut v1829: u32 = v1828 ^ 70423924u32;
    let mut v1830: u64 = v1829 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1013, v1830);
    let mut v1832: u32 = v1732.wrapping_add(1596133983u32);
    let mut v1833: u32 = v1832.wrapping_sub(v1735);
    let mut v1834: u64 = v1833 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1823, v1834);
    let mut v1836: u32 = v1774.wrapping_add(1455298480u32);
    let mut v1837: u64 = v1806 << 1 as u64;
    let mut v1838: u64 = v1837
        .wrapping_add(1221212452 as u64);
    let mut v1839: u64 = v1838 & (1277311384 as u64);
    let mut v1840: u64 = (0 as u64)
        .wrapping_sub(v1839);
    let mut v1841: u64 = v1840 & (4294967288 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1795, v1841);
    let mut v1843: u32 = v1815 ^ 2128609215u32;
    let mut v1844: u64 = v1843 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v973, v1844);
    let mut v1846: u32 = v1815 & 4276092863u32;
    let mut v1847: u64 = v1846 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1276, v1847);
    let mut v1849: u32 = v1827 ^ 3285155763u32;
    let mut v1850: u64 = v1849 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1091, v1850);
    let mut v1852: u32 = v1827 & 3285155763u32;
    let mut v1853: u64 = v1852 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1289, v1853);
    let mut v1855: u8 = ((v1821
        == 1249788162 as u64 as u32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    (*s).v1856 = (*s)
        .v6
        .wrapping_add(18446744073709551016 as u64);
    let mut v1857: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1856);
    (*s).v1858 = (*s)
        .v6
        .wrapping_add(18446744073709551056 as u64);
    let mut v1859: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1858);
    let mut v1860: u64 = if v1855 as i32 != 0 {
        v1859
    } else {
        v1857
    };
    let mut v1861: u64 = v1860 & (4294967295 as u64);
    let mut v1862: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550280 as u64);
    temari_payload_write_sized::<4>(ctx, v1862, v1861);
    (*s).v1864 = (*s)
        .v6
        .wrapping_add(18446744073709551088 as u64);
    let mut v1865: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1864);
    let mut v1866: u64 = if v1855 as i32 != 0 {
        v1865
    } else {
        v1859
    };
    (*s).v1867 = (*s)
        .v6
        .wrapping_add(18446744073709551208 as u64);
    let mut v1868: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1867);
    let mut v1869: u64 = if v1855 as i32 != 0 {
        v1868
    } else {
        v1865
    };
    let mut v1870: u64 = v1869 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1858, v1870);
    let mut v1872: u64 = if v1855 as i32 != 0 {
        v1857
    } else {
        v1868
    };
    (*s).v1873 = (*s)
        .v6
        .wrapping_add(18446744073709550656 as u64);
    let mut v1874: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1873);
    (*s).v1875 = (*s)
        .v6
        .wrapping_add(18446744073709550800 as u64);
    let mut v1876: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1875);
    let mut v1877: u64 = if v1855 as i32 != 0 {
        v1876
    } else {
        v1874
    };
    (*s).v1878 = (*s)
        .v6
        .wrapping_add(18446744073709550688 as u64);
    let mut v1879: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1878);
    let mut v1880: u64 = if v1855 as i32 != 0 {
        v1879
    } else {
        v1876
    };
    let mut v1881: u64 = v1880 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1725, v1881);
    (*s).v1883 = (*s)
        .v6
        .wrapping_add(18446744073709550664 as u64);
    let mut v1884: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1883);
    let mut v1885: u64 = if v1855 as i32 != 0 {
        v1874
    } else {
        v1884
    };
    let mut v1886: u64 = v1885 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1867, v1886);
    let mut v1888: u64 = if v1855 as i32 != 0 {
        v1884
    } else {
        v1879
    };
    let mut v1889: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1539);
    (*s).v1890 = (*s)
        .v6
        .wrapping_add(18446744073709550576 as u64);
    let mut v1891: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1890);
    let mut v1892: u64 = if v1855 as i32 != 0 {
        v1891
    } else {
        v1889
    };
    let mut v1893: u64 = v1892 & (4294967295 as u64);
    let mut v1894: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550256 as u64);
    temari_payload_write_sized::<4>(ctx, v1894, v1893);
    (*s).v1896 = (*s)
        .v6
        .wrapping_add(18446744073709551232 as u64);
    let mut v1897: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1896);
    let mut v1898: u64 = if v1855 as i32 != 0 {
        v1897
    } else {
        v1891
    };
    let mut v1899: u64 = v1898 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1890, v1899);
    let mut v1901: u64 = temari_payload_read_sized::<8>(ctx, (*s).v862);
    let mut v1902: u64 = if v1855 as i32 != 0 {
        v1889
    } else {
        v1901
    };
    let mut v1903: u64 = v1902 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1539, v1903);
    let mut v1905: u64 = if v1855 as i32 != 0 {
        v1901
    } else {
        v1897
    };
    (*s).v1906 = (*s)
        .v6
        .wrapping_add(18446744073709551360 as u64);
    let mut v1907: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1906);
    let mut v1908: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1040);
    let mut v1909: u64 = if v1855 as i32 != 0 {
        v1908
    } else {
        v1907
    };
    let mut v1910: u64 = v1909 & (4294967295 as u64);
    let mut v1911: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550288 as u64);
    temari_payload_write_sized::<4>(ctx, v1911, v1910);
    (*s).v1913 = (*s)
        .v6
        .wrapping_add(18446744073709550776 as u64);
    let mut v1914: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1913);
    let mut v1915: u64 = if v1855 as i32 != 0 {
        v1914
    } else {
        v1908
    };
    let mut v1916: u64 = v1915 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1040, v1916);
    (*s).v1918 = (*s)
        .v6
        .wrapping_add(18446744073709550824 as u64);
    let mut v1919: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1918);
    let mut v1920: u64 = if v1855 as i32 != 0 {
        v1919
    } else {
        v1914
    };
    let mut v1921: u64 = v1920 & (4294967295 as u64);
    let mut v1922: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550192 as u64);
    temari_payload_write_sized::<4>(ctx, v1922, v1921);
    let mut v1924: u64 = if v1855 as i32 != 0 {
        v1907
    } else {
        v1919
    };
    let mut v1925: u64 = v1924 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1906, v1925);
    (*s).v1927 = (*s)
        .v6
        .wrapping_add(18446744073709550528 as u64);
    let mut v1928: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1927);
    (*s).v1929 = (*s)
        .v6
        .wrapping_add(18446744073709551256 as u64);
    let mut v1930: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1929);
    let mut v1931: u64 = if v1855 as i32 != 0 {
        v1930
    } else {
        v1928
    };
    let mut v1932: u64 = v1931 & (4294967295 as u64);
    let mut v1933: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550272 as u64);
    temari_payload_write_sized::<4>(ctx, v1933, v1932);
    let mut v1935: u32 = v1930 as u32;
    let mut v1936: u32 = if v1855 as i32 != 0 {
        v1836
    } else {
        v1935
    };
    (*s).v1937 = (*s)
        .v6
        .wrapping_add(18446744073709551032 as u64);
    let mut v1938: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1937);
    let mut v1939: u32 = v1938 as u32;
    let mut v1940: u64 = if v1855 as i32 != 0 {
        v1928
    } else {
        v1938
    };
    let mut v1941: u64 = v1940 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1759, v1941);
    let mut v1943: u32 = if v1855 as i32 != 0 {
        v1939
    } else {
        v1836
    };
    (*s).v1944 = (*s)
        .v6
        .wrapping_add(18446744073709551368 as u64);
    let mut v1945: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1944);
    (*s).v1946 = (*s)
        .v6
        .wrapping_add(18446744073709550744 as u64);
    let mut v1947: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1946);
    let mut v1948: u64 = if v1855 as i32 != 0 {
        v1947
    } else {
        v1945
    };
    let mut v1949: u64 = v1948 & (4294967295 as u64);
    let mut v1950: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550240 as u64);
    temari_payload_write_sized::<4>(ctx, v1950, v1949);
    (*s).v1952 = (*s)
        .v6
        .wrapping_add(18446744073709550672 as u64);
    let mut v1953: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1952);
    let mut v1954: u64 = if v1855 as i32 != 0 {
        v1953
    } else {
        v1947
    };
    (*s).v1955 = (*s)
        .v6
        .wrapping_add(18446744073709550856 as u64);
    let mut v1956: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1955);
    let mut v1957: u64 = if v1855 as i32 != 0 {
        v1956
    } else {
        v1953
    };
    let mut v1958: u64 = v1957 & (4294967295 as u64);
    let mut v1959: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550208 as u64);
    temari_payload_write_sized::<4>(ctx, v1959, v1958);
    let mut v1961: u64 = if v1855 as i32 != 0 {
        v1945
    } else {
        v1956
    };
    let mut v1962: u64 = v1961 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1944, v1962);
    (*s).v1964 = (*s)
        .v6
        .wrapping_add(18446744073709551176 as u64);
    let mut v1965: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1964);
    (*s).v1966 = (*s)
        .v6
        .wrapping_add(18446744073709551184 as u64);
    let mut v1967: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1966);
    let mut v1968: u64 = if v1855 as i32 != 0 {
        v1967
    } else {
        v1965
    };
    let mut v1969: u64 = v1968 & (4294967295 as u64);
    let mut v1970: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550144 as u64);
    temari_payload_write_sized::<4>(ctx, v1970, v1969);
    (*s).v1972 = (*s)
        .v6
        .wrapping_add(18446744073709551008 as u64);
    let mut v1973: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1972);
    let mut v1974: u64 = if v1855 as i32 != 0 {
        v1973
    } else {
        v1967
    };
    (*s).v1975 = (*s)
        .v6
        .wrapping_add(18446744073709551168 as u64);
    let mut v1976: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1975);
    let mut v1977: u64 = if v1855 as i32 != 0 {
        v1976
    } else {
        v1973
    };
    let mut v1978: u64 = v1977 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1966, v1978);
    let mut v1980: u64 = if v1855 as i32 != 0 {
        v1965
    } else {
        v1976
    };
    let mut v1981: u64 = v1980 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1975, v1981);
    (*s).v1983 = (*s)
        .v6
        .wrapping_add(18446744073709550792 as u64);
    let mut v1984: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1983);
    (*s).v1985 = (*s)
        .v6
        .wrapping_add(18446744073709550840 as u64);
    let mut v1986: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1985);
    let mut v1987: u64 = if v1855 as i32 != 0 {
        v1986
    } else {
        v1984
    };
    let mut v1988: u64 = v1987 & (4294967295 as u64);
    let mut v1989: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550120 as u64);
    temari_payload_write_sized::<4>(ctx, v1989, v1988);
    (*s).v1991 = (*s)
        .v6
        .wrapping_add(18446744073709551328 as u64);
    let mut v1992: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1991);
    let mut v1993: u64 = if v1855 as i32 != 0 {
        v1992
    } else {
        v1986
    };
    (*s).v1994 = (*s)
        .v6
        .wrapping_add(18446744073709550728 as u64);
    let mut v1995: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1994);
    let mut v1996: u64 = if v1855 as i32 != 0 {
        v1995
    } else {
        v1992
    };
    let mut v1997: u64 = v1996 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1985, v1997);
    let mut v1999: u64 = if v1855 as i32 != 0 {
        v1984
    } else {
        v1995
    };
    let mut v2000: u64 = v1999 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1991, v2000);
    (*s).v2002 = (*s)
        .v6
        .wrapping_add(18446744073709551248 as u64);
    let mut v2003: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2002);
    let mut v2004: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1496);
    let mut v2005: u64 = if v1855 as i32 != 0 {
        v2004
    } else {
        v2003
    };
    let mut v2006: u64 = v2005 & (4294967295 as u64);
    let mut v2007: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550264 as u64);
    temari_payload_write_sized::<4>(ctx, v2007, v2006);
    let mut v2009: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1013);
    let mut v2010: u64 = if v1855 as i32 != 0 {
        v2009
    } else {
        v2004
    };
    let mut v2011: u64 = v2010 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1496, v2011);
    (*s).v2013 = (*s)
        .v6
        .wrapping_add(18446744073709551040 as u64);
    let mut v2014: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2013);
    let mut v2015: u64 = if v1855 as i32 != 0 {
        v2014
    } else {
        v2009
    };
    let mut v2016: u64 = v2015 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1013, v2016);
    let mut v2018: u64 = if v1855 as i32 != 0 {
        v2003
    } else {
        v2014
    };
    let mut v2019: u64 = v2018 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2013, v2019);
    (*s).v2021 = (*s)
        .v6
        .wrapping_add(18446744073709551392 as u64);
    let mut v2022: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2021);
    (*s).v2023 = (*s)
        .v6
        .wrapping_add(18446744073709551408 as u64);
    let mut v2024: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2023);
    let mut v2025: u64 = if v1855 as i32 != 0 {
        v2024
    } else {
        v2022
    };
    let mut v2026: u64 = v2025 & (4294967295 as u64);
    let mut v2027: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550216 as u64);
    temari_payload_write_sized::<4>(ctx, v2027, v2026);
    (*s).v2029 = (*s)
        .v6
        .wrapping_add(18446744073709550680 as u64);
    let mut v2030: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2029);
    let mut v2031: u64 = if v1855 as i32 != 0 {
        v2030
    } else {
        v2024
    };
    let mut v2032: u64 = v2031 & (4294967295 as u64);
    let mut v2033: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550320 as u64);
    temari_payload_write_sized::<4>(ctx, v2033, v2032);
    (*s).v2035 = (*s)
        .v6
        .wrapping_add(18446744073709550736 as u64);
    let mut v2036: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2035);
    let mut v2037: u64 = if v1855 as i32 != 0 {
        v2036
    } else {
        v2030
    };
    let mut v2038: u64 = v2037 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2023, v2038);
    let mut v2040: u64 = if v1855 as i32 != 0 {
        v2022
    } else {
        v2036
    };
    let mut v2041: u64 = v2040 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2021, v2041);
    let mut v2043: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1572);
    (*s).v2044 = (*s)
        .v6
        .wrapping_add(18446744073709551072 as u64);
    let mut v2045: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2044);
    let mut v2046: u64 = if v1855 as i32 != 0 {
        v2045
    } else {
        v2043
    };
    let mut v2047: u64 = v2046 & (4294967295 as u64);
    let mut v2048: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550352 as u64);
    temari_payload_write_sized::<4>(ctx, v2048, v2047);
    (*s).v2050 = (*s)
        .v6
        .wrapping_add(18446744073709551456 as u64);
    let mut v2051: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2050);
    let mut v2052: u64 = if v1855 as i32 != 0 {
        v2051
    } else {
        v2045
    };
    let mut v2053: u64 = v2052 & (4294967295 as u64);
    let mut v2054: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550344 as u64);
    temari_payload_write_sized::<4>(ctx, v2054, v2053);
    (*s).v2056 = (*s)
        .v6
        .wrapping_add(18446744073709551272 as u64);
    let mut v2057: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2056);
    let mut v2058: u64 = if v1855 as i32 != 0 {
        v2057
    } else {
        v2051
    };
    let mut v2059: u64 = v2058 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2050, v2059);
    let mut v2061: u64 = if v1855 as i32 != 0 {
        v2043
    } else {
        v2057
    };
    let mut v2062: u64 = v2061 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1572, v2062);
    (*s).v2064 = (*s)
        .v6
        .wrapping_add(18446744073709550880 as u64);
    let mut v2065: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2064);
    (*s).v2066 = (*s)
        .v6
        .wrapping_add(18446744073709551496 as u64);
    let mut v2067: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2066);
    let mut v2068: u64 = if v1855 as i32 != 0 {
        v2067
    } else {
        v2065
    };
    let mut v2069: u64 = v2068 & (4294967295 as u64);
    (*s).v2070 = (*s)
        .v6
        .wrapping_add(18446744073709550448 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2070, v2069);
    let mut v2072: u64 = temari_payload_read_sized::<4>(ctx, (*s).v866);
    let mut v2073: u64 = if v1855 as i32 != 0 {
        v2072
    } else {
        v2067
    };
    let mut v2074: u64 = v2073 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2066, v2074);
    (*s).v2076 = (*s)
        .v6
        .wrapping_add(18446744073709550920 as u64);
    let mut v2077: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2076);
    let mut v2078: u64 = if v1855 as i32 != 0 {
        v2077
    } else {
        v2072
    };
    let mut v2079: u64 = v2078 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v866, v2079);
    let mut v2081: u64 = if v1855 as i32 != 0 {
        v2065
    } else {
        v2077
    };
    let mut v2082: u64 = v2081 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1468, v2082);
    (*s).v2084 = (*s)
        .v6
        .wrapping_add(18446744073709550944 as u64);
    let mut v2085: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2084);
    (*s).v2086 = (*s)
        .v6
        .wrapping_add(18446744073709551520 as u64);
    let mut v2087: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2086);
    let mut v2088: u64 = if v1855 as i32 != 0 {
        v2087
    } else {
        v2085
    };
    let mut v2089: u64 = v2088 & (4294967295 as u64);
    (*s).v2090 = (*s)
        .v6
        .wrapping_add(18446744073709550592 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2090, v2089);
    (*s).v2092 = (*s)
        .v6
        .wrapping_add(18446744073709551504 as u64);
    let mut v2093: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2092);
    let mut v2094: u64 = if v1855 as i32 != 0 {
        v2093
    } else {
        v2087
    };
    let mut v2095: u64 = v2094 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2086, v2095);
    (*s).v2097 = (*s)
        .v6
        .wrapping_add(18446744073709551048 as u64);
    let mut v2098: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2097);
    let mut v2099: u64 = if v1855 as i32 != 0 {
        v2098
    } else {
        v2093
    };
    let mut v2100: u64 = v2099 & (4294967295 as u64);
    (*s).v2101 = (*s)
        .v6
        .wrapping_add(18446744073709550552 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2101, v2100);
    let mut v2103: u64 = if v1855 as i32 != 0 {
        v2085
    } else {
        v2098
    };
    let mut v2104: u64 = v2103 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2092, v2104);
    (*s).v2106 = (*s)
        .v6
        .wrapping_add(18446744073709551216 as u64);
    let mut v2107: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2106);
    (*s).v2108 = (*s)
        .v6
        .wrapping_add(18446744073709551464 as u64);
    let mut v2109: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2108);
    let mut v2110: u64 = if v1855 as i32 != 0 {
        v2109
    } else {
        v2107
    };
    let mut v2111: u64 = v2110 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1707, v2111);
    let mut v2113: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1157);
    let mut v2114: u64 = if v1855 as i32 != 0 {
        v2113
    } else {
        v2109
    };
    let mut v2115: u64 = v2114 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2108, v2115);
    let mut v2117: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1411);
    let mut v2118: u64 = if v1855 as i32 != 0 {
        v2107
    } else {
        v2117
    };
    let mut v2119: u64 = v2118 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1427, v2119);
    let mut v2121: u64 = if v1855 as i32 != 0 {
        v2117
    } else {
        v2113
    };
    let mut v2122: u64 = v2121 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1157, v2122);
    (*s).v2124 = (*s)
        .v6
        .wrapping_add(18446744073709551104 as u64);
    let mut v2125: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2124);
    let mut v2126: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1823);
    let mut v2127: u64 = if v1855 as i32 != 0 {
        v2126
    } else {
        v2125
    };
    let mut v2128: u64 = v2127 & (4294967295 as u64);
    (*s).v2129 = (*s)
        .v6
        .wrapping_add(18446744073709550720 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2129, v2128);
    let mut v2131: u64 = temari_payload_read_sized::<8>(ctx, (*s).v878);
    let mut v2132: u64 = if v1855 as i32 != 0 {
        v2131
    } else {
        v2126
    };
    let mut v2133: u64 = v2132 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1823, v2133);
    let mut v2135: u64 = temari_payload_read_sized::<8>(ctx, (*s).v920);
    let mut v2136: u64 = if v1855 as i32 != 0 {
        v2135
    } else {
        v2131
    };
    let mut v2137: u64 = v2136 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v878, v2137);
    let mut v2139: u64 = if v1855 as i32 != 0 {
        v2125
    } else {
        v2135
    };
    let mut v2140: u64 = v2139 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v920, v2140);
    let mut v2142: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1010);
    (*s).v2143 = (*s)
        .v6
        .wrapping_add(18446744073709550888 as u64);
    let mut v2144: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2143);
    let mut v2145: u64 = if v1855 as i32 != 0 {
        v2144
    } else {
        v2142
    };
    let mut v2146: u64 = v2145 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1811, v2146);
    (*s).v2148 = (*s)
        .v6
        .wrapping_add(18446744073709551376 as u64);
    let mut v2149: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2148);
    let mut v2150: u64 = if v1855 as i32 != 0 {
        v2149
    } else {
        v2144
    };
    let mut v2151: u64 = v2150 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1411, v2151);
    (*s).v2153 = (*s)
        .v6
        .wrapping_add(18446744073709550704 as u64);
    let mut v2154: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2153);
    let mut v2155: u64 = if v1855 as i32 != 0 {
        v2154
    } else {
        v2149
    };
    let mut v2156: u64 = v2155 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2148, v2156);
    let mut v2158: u64 = if v1855 as i32 != 0 {
        v2142
    } else {
        v2154
    };
    let mut v2159: u64 = v2158 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1010, v2159);
    (*s).v2161 = (*s)
        .v6
        .wrapping_add(18446744073709550304 as u64);
    let mut v2162: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2161);
    let mut v2163: u64 = (*s)
        .v6
        .wrapping_add(18446744073709551024 as u64);
    let mut v2164: u64 = temari_payload_read_sized::<4>(ctx, v2163);
    let mut v2165: u64 = if v1855 as i32 != 0 {
        v2164
    } else {
        v2162
    };
    let mut v2166: u64 = v2165 & (4294967295 as u64);
    let mut v2167: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549992 as u64);
    temari_payload_write_sized::<4>(ctx, v2167, v2166);
    let mut v2169: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550968 as u64);
    let mut v2170: u64 = temari_payload_read_sized::<4>(ctx, v2169);
    let mut v2171: u64 = if v1855 as i32 != 0 {
        v2170
    } else {
        v2164
    };
    let mut v2172: u64 = v2171 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, v2163, v2172);
    let mut v2174: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1038);
    let mut v2175: u64 = if v1855 as i32 != 0 {
        v2174
    } else {
        v2170
    };
    let mut v2176: u64 = v2175 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, v2169, v2176);
    let mut v2178: u64 = if v1855 as i32 != 0 {
        v2162
    } else {
        v2174
    };
    let mut v2179: u64 = v2178 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1038, v2179);
    let mut v2181: u64 = temari_payload_read_sized::<1>(ctx, v1696);
    let mut v2182: u64 = v2181 & (2 as u64);
    let mut v2183: u8 = ((v2182 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v2184: u64 = if v2183 as i32 != 0 {
        v1872
    } else {
        v1866
    };
    let mut v2185: u64 = v2184 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1856, v2185);
    let mut v2187: u64 = if v2183 as i32 != 0 {
        v1866
    } else {
        v1872
    };
    let mut v2188: u64 = v2187 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1864, v2188);
    let mut v2190: u64 = if v2183 as i32 != 0 {
        v1888
    } else {
        v1877
    };
    let mut v2191: u64 = v2190 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1883, v2191);
    let mut v2193: u64 = if v2183 as i32 != 0 {
        v1877
    } else {
        v1888
    };
    let mut v2194: u64 = v2193 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1875, v2194);
    let mut v2196: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1867);
    let mut v2197: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1725);
    let mut v2198: u64 = if v2183 as i32 != 0 {
        v2197
    } else {
        v2196
    };
    let mut v2199: u64 = v2198 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1878, v2199);
    let mut v2201: u64 = if v2183 as i32 != 0 {
        v2196
    } else {
        v2197
    };
    let mut v2202: u64 = v2201 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1873, v2202);
    let mut v2204: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1858);
    let mut v2205: u64 = temari_payload_read_sized::<4>(ctx, v1862);
    let mut v2206: u64 = if v2183 as i32 != 0 {
        v2205
    } else {
        v2204
    };
    let mut v2207: u64 = v2206 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1858, v2207);
    let mut v2209: u64 = if v2183 as i32 != 0 {
        v2204
    } else {
        v2205
    };
    let mut v2210: u64 = v2209 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1867, v2210);
    let mut v2212: u64 = temari_payload_read_sized::<4>(ctx, v1894);
    let mut v2213: u64 = if v2183 as i32 != 0 {
        v1905
    } else {
        v2212
    };
    let mut v2214: u64 = v2213 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v862, v2214);
    let mut v2216: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1539);
    let mut v2217: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1890);
    let mut v2218: u64 = if v2183 as i32 != 0 {
        v2217
    } else {
        v2216
    };
    let mut v2219: u64 = v2218 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1896, v2219);
    let mut v2221: u64 = if v2183 as i32 != 0 {
        v2216
    } else {
        v2217
    };
    let mut v2222: u64 = v2221 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1539, v2222);
    let mut v2224: u64 = if v2183 as i32 != 0 {
        v2212
    } else {
        v1905
    };
    let mut v2225: u64 = v2224 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1890, v2225);
    let mut v2227: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1906);
    let mut v2228: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1040);
    let mut v2229: u64 = if v2183 as i32 != 0 {
        v2228
    } else {
        v2227
    };
    let mut v2230: u64 = v2229 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1913, v2230);
    let mut v2232: u64 = if v2183 as i32 != 0 {
        v2227
    } else {
        v2228
    };
    let mut v2233: u64 = v2232 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1906, v2233);
    let mut v2235: u64 = temari_payload_read_sized::<4>(ctx, v1911);
    let mut v2236: u64 = temari_payload_read_sized::<4>(ctx, v1922);
    let mut v2237: u64 = if v2183 as i32 != 0 {
        v2236
    } else {
        v2235
    };
    let mut v2238: u64 = v2237 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1918, v2238);
    let mut v2240: u64 = if v2183 as i32 != 0 {
        v2235
    } else {
        v2236
    };
    let mut v2241: u64 = v2240 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1040, v2241);
    let mut v2243: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1759);
    let mut v2244: u32 = v2243 as u32;
    let mut v2245: u32 = if v2183 as i32 != 0 {
        v2244
    } else {
        v1936
    };
    let mut v2246: u64 = v2245 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1927, v2246);
    let mut v2248: u32 = if v2183 as i32 != 0 {
        v1936
    } else {
        v2244
    };
    let mut v2249: u64 = v2248 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1759, v2249);
    let mut v2251: u64 = temari_payload_read_sized::<4>(ctx, v1933);
    let mut v2252: u32 = v2251 as u32;
    let mut v2253: u32 = if v2183 as i32 != 0 {
        v1943
    } else {
        v2252
    };
    let mut v2254: u64 = v2253 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1937, v2254);
    let mut v2256: u32 = if v2183 as i32 != 0 {
        v2252
    } else {
        v1943
    };
    let mut v2257: u64 = v2256 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1929, v2257);
    let mut v2259: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1944);
    let mut v2260: u64 = if v2183 as i32 != 0 {
        v1954
    } else {
        v2259
    };
    let mut v2261: u64 = v2260 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1952, v2261);
    let mut v2263: u64 = if v2183 as i32 != 0 {
        v2259
    } else {
        v1954
    };
    let mut v2264: u64 = v2263 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1944, v2264);
    let mut v2266: u64 = temari_payload_read_sized::<4>(ctx, v1959);
    let mut v2267: u64 = temari_payload_read_sized::<4>(ctx, v1950);
    let mut v2268: u64 = if v2183 as i32 != 0 {
        v2267
    } else {
        v2266
    };
    let mut v2269: u64 = v2268 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1946, v2269);
    let mut v2271: u64 = if v2183 as i32 != 0 {
        v2266
    } else {
        v2267
    };
    let mut v2272: u64 = v2271 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1955, v2272);
    let mut v2274: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1975);
    let mut v2275: u64 = if v2183 as i32 != 0 {
        v2274
    } else {
        v1974
    };
    let mut v2276: u64 = v2275 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1964, v2276);
    let mut v2278: u64 = if v2183 as i32 != 0 {
        v1974
    } else {
        v2274
    };
    let mut v2279: u64 = v2278 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1972, v2279);
    let mut v2281: u64 = temari_payload_read_sized::<4>(ctx, v1970);
    let mut v2282: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1966);
    let mut v2283: u64 = if v2183 as i32 != 0 {
        v2282
    } else {
        v2281
    };
    let mut v2284: u64 = v2283 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1975, v2284);
    let mut v2286: u64 = if v2183 as i32 != 0 {
        v2281
    } else {
        v2282
    };
    let mut v2287: u64 = v2286 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1966, v2287);
    let mut v2289: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1991);
    let mut v2290: u64 = if v2183 as i32 != 0 {
        v2289
    } else {
        v1993
    };
    let mut v2291: u64 = v2290 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1983, v2291);
    let mut v2293: u64 = if v2183 as i32 != 0 {
        v1993
    } else {
        v2289
    };
    let mut v2294: u64 = v2293 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1991, v2294);
    let mut v2296: u64 = temari_payload_read_sized::<4>(ctx, v1989);
    let mut v2297: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1985);
    let mut v2298: u64 = if v2183 as i32 != 0 {
        v2297
    } else {
        v2296
    };
    let mut v2299: u64 = v2298 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1994, v2299);
    let mut v2301: u64 = if v2183 as i32 != 0 {
        v2296
    } else {
        v2297
    };
    let mut v2302: u64 = v2301 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1985, v2302);
    let mut v2304: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1496);
    let mut v2305: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2013);
    let mut v2306: u64 = if v2183 as i32 != 0 {
        v2305
    } else {
        v2304
    };
    let mut v2307: u64 = v2306 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2002, v2307);
    let mut v2309: u64 = if v2183 as i32 != 0 {
        v2304
    } else {
        v2305
    };
    let mut v2310: u64 = v2309 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1725, v2310);
    let mut v2312: u64 = temari_payload_read_sized::<4>(ctx, v2007);
    let mut v2313: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1013);
    let mut v2314: u64 = if v2183 as i32 != 0 {
        v2313
    } else {
        v2312
    };
    let mut v2315: u64 = v2314 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2013, v2315);
    let mut v2317: u64 = if v2183 as i32 != 0 {
        v2312
    } else {
        v2313
    };
    let mut v2318: u64 = v2317 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1013, v2318);
    let mut v2320: u64 = temari_payload_read_sized::<4>(ctx, v2027);
    let mut v2321: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2023);
    let mut v2322: u64 = if v2183 as i32 != 0 {
        v2321
    } else {
        v2320
    };
    let mut v2323: u64 = v2322 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2035, v2323);
    let mut v2325: u64 = if v2183 as i32 != 0 {
        v2320
    } else {
        v2321
    };
    let mut v2326: u64 = v2325 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2023, v2326);
    let mut v2328: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2021);
    let mut v2329: u64 = temari_payload_read_sized::<4>(ctx, v2033);
    let mut v2330: u64 = if v2183 as i32 != 0 {
        v2329
    } else {
        v2328
    };
    let mut v2331: u64 = v2330 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2029, v2331);
    let mut v2333: u64 = if v2183 as i32 != 0 {
        v2328
    } else {
        v2329
    };
    let mut v2334: u64 = v2333 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2021, v2334);
    let mut v2336: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2050);
    let mut v2337: u64 = temari_payload_read_sized::<4>(ctx, v2048);
    let mut v2338: u64 = if v2183 as i32 != 0 {
        v2337
    } else {
        v2336
    };
    let mut v2339: u64 = v2338 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2044, v2339);
    let mut v2341: u64 = if v2183 as i32 != 0 {
        v2336
    } else {
        v2337
    };
    let mut v2342: u64 = v2341 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2056, v2342);
    let mut v2344: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1572);
    let mut v2345: u64 = temari_payload_read_sized::<4>(ctx, v2054);
    let mut v2346: u64 = if v2183 as i32 != 0 {
        v2345
    } else {
        v2344
    };
    let mut v2347: u64 = v2346 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2050, v2347);
    let mut v2349: u64 = if v2183 as i32 != 0 {
        v2344
    } else {
        v2345
    };
    let mut v2350: u64 = v2349 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1572, v2350);
    let mut v2352: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2066);
    let mut v2353: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1468);
    let mut v2354: u64 = if v2183 as i32 != 0 {
        v2353
    } else {
        v2352
    };
    let mut v2355: u64 = v2354 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2064, v2355);
    let mut v2357: u64 = if v2183 as i32 != 0 {
        v2352
    } else {
        v2353
    };
    let mut v2358: u64 = v2357 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1468, v2358);
    let mut v2360: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2070);
    let mut v2361: u64 = temari_payload_read_sized::<4>(ctx, (*s).v866);
    let mut v2362: u64 = if v2183 as i32 != 0 {
        v2361
    } else {
        v2360
    };
    let mut v2363: u64 = v2362 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2076, v2363);
    let mut v2365: u64 = if v2183 as i32 != 0 {
        v2360
    } else {
        v2361
    };
    let mut v2366: u64 = v2365 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2066, v2366);
    let mut v2368: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2086);
    let mut v2369: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2092);
    let mut v2370: u64 = if v2183 as i32 != 0 {
        v2369
    } else {
        v2368
    };
    let mut v2371: u64 = v2370 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2084, v2371);
    let mut v2373: u64 = if v2183 as i32 != 0 {
        v2368
    } else {
        v2369
    };
    let mut v2374: u64 = v2373 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2092, v2374);
    let mut v2376: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2090);
    let mut v2377: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2101);
    let mut v2378: u64 = if v2183 as i32 != 0 {
        v2377
    } else {
        v2376
    };
    let mut v2379: u64 = v2378 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2097, v2379);
    let mut v2381: u64 = if v2183 as i32 != 0 {
        v2376
    } else {
        v2377
    };
    let mut v2382: u64 = v2381 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2086, v2382);
    let mut v2384: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2108);
    let mut v2385: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1427);
    let mut v2386: u64 = if v2183 as i32 != 0 {
        v2385
    } else {
        v2384
    };
    let mut v2387: u64 = v2386 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2106, v2387);
    let mut v2389: u64 = if v2183 as i32 != 0 {
        v2384
    } else {
        v2385
    };
    let mut v2390: u64 = v2389 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1427, v2390);
    let mut v2392: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1157);
    let mut v2393: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1707);
    let mut v2394: u64 = if v2183 as i32 != 0 {
        v2393
    } else {
        v2392
    };
    let mut v2395: u64 = v2394 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2108, v2395);
    let mut v2397: u64 = if v2183 as i32 != 0 {
        v2392
    } else {
        v2393
    };
    let mut v2398: u64 = v2397 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1157, v2398);
    let mut v2400: u64 = temari_payload_read_sized::<8>(ctx, (*s).v878);
    let mut v2401: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2129);
    let mut v2402: u64 = if v2183 as i32 != 0 {
        v2401
    } else {
        v2400
    };
    let mut v2403: u64 = v2402 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1707, v2403);
    let mut v2405: u64 = if v2183 as i32 != 0 {
        v2400
    } else {
        v2401
    };
    let mut v2406: u64 = v2405 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v878, v2406);
    let mut v2408: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1823);
    let mut v2409: u64 = temari_payload_read_sized::<8>(ctx, (*s).v920);
    let mut v2410: u64 = if v2183 as i32 != 0 {
        v2409
    } else {
        v2408
    };
    let mut v2411: u64 = v2410 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2124, v2411);
    let mut v2413: u64 = if v2183 as i32 != 0 {
        v2408
    } else {
        v2409
    };
    let mut v2414: u64 = v2413 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1496, v2414);
    let mut v2416: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2148);
    let mut v2417: u32 = v2416 as u32;
    let mut v2418: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1811);
    let mut v2419: u32 = v2418 as u32;
    let mut v2420: u32 = if v2183 as i32 != 0 {
        v2419
    } else {
        v2417
    };
    let mut v2421: u64 = v2420 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2143, v2421);
    let mut v2423: u32 = if v2183 as i32 != 0 {
        v2417
    } else {
        v2419
    };
    let mut v2424: u64 = v2423 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2153, v2424);
    let mut v2426: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1010);
    let mut v2427: u32 = v2426 as u32;
    let mut v2428: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1411);
    let mut v2429: u32 = v2428 as u32;
    let mut v2430: u32 = if v2183 as i32 != 0 {
        v2429
    } else {
        v2427
    };
    let mut v2431: u64 = v2430 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v2148, v2431);
    let mut v2433: u32 = if v2183 as i32 != 0 {
        v2427
    } else {
        v2429
    };
    let mut v2434: u64 = v2433 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v866, v2434);
    let mut v2436: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1807);
    let mut v2437: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1795);
    let mut v2438: u32 = v2437 as u32;
    let mut v2439: u32 = v2436 as u32;
    let mut v2440: u32 = v2438.wrapping_add(v2439);
    let mut v2441: u32 = v2440.wrapping_add(1249261918u32);
    let mut v2442: u64 = v2441 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1795, v2442);
    let mut v2444: u32 = v2441 & 2u32;
    let mut v2445: u32 = v2440 & 1u32;
    let mut v2446: u8 = ((v2445 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v2447: u64 = temari_payload_read_sized::<8>(ctx, (*s).v925);
    let mut v2448: u32 = v2447 as u32;
    let mut v2449: u64 = temari_payload_read_sized::<4>(ctx, (*s).v710);
    let mut v2450: u32 = v2449 as u32;
    let mut v2451: u32 = if v2446 as i32 != 0 {
        v2450
    } else {
        v2448
    };
    let mut v2452: u64 = temari_payload_read_sized::<4>(ctx, (*s).v871);
    let mut v2453: u32 = v2452 as u32;
    let mut v2454: u32 = if v2446 as i32 != 0 {
        v2453
    } else {
        v2450
    };
    let mut v2455: u64 = temari_payload_read_sized::<4>(ctx, (*s).v969);
    let mut v2456: u32 = v2455 as u32;
    let mut v2457: u32 = if v2446 as i32 != 0 {
        v2448
    } else {
        v2456
    };
    let mut v2458: u32 = if v2446 as i32 != 0 {
        v2456
    } else {
        v2453
    };
    let mut v2459: u8 = ((v2444 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v2460: u32 = if v2459 as i32 != 0 {
        v2454
    } else {
        v2457
    };
    let mut v2461: u32 = if v2459 as i32 != 0 {
        v2457
    } else {
        v2454
    };
    let mut v2462: u32 = if v2459 as i32 != 0 {
        v2458
    } else {
        v2451
    };
    let mut v2463: u32 = if v2459 as i32 != 0 {
        v2451
    } else {
        v2458
    };
    let mut v2464: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550184 as u64);
    let mut v2465: u64 = temari_payload_read_sized::<4>(ctx, v2464);
    let mut v2466: u32 = v2465 as u32;
    let mut v2467: u32 = v2461 ^ v2466;
    let mut v2468: u32 = v2467 ^ v2430;
    let mut v2469: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550200 as u64);
    let mut v2470: u64 = temari_payload_read_sized::<4>(ctx, v2469);
    let mut v2471: u32 = v2470 as u32;
    let mut v2472: u32 = v2460 ^ v2471;
    let mut v2473: u32 = v2472 ^ v2433;
    let mut v2474: u64 = v2473 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1823, v2474);
    let mut v2476: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550064 as u64);
    let mut v2477: u64 = temari_payload_read_sized::<4>(ctx, v2476);
    let mut v2478: u32 = v2477 as u32;
    let mut v2479: u32 = v2463 ^ v2478;
    let mut v2480: u32 = v2479 ^ v2423;
    let mut v2481: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550248 as u64);
    let mut v2482: u64 = temari_payload_read_sized::<4>(ctx, v2481);
    let mut v2483: u32 = v2482 as u32;
    let mut v2484: u32 = v2462 ^ v2483;
    let mut v2485: u32 = v2484 ^ v2420;
    let mut v2486: u32 = v2485 ^ 1397587714u32;
    let mut v2487: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549336 as u64);
    let mut v2488: u64 = temari_payload_read_sized::<8>(ctx, v2487);
    let mut v2489: u32 = v2488 as u32;
    let mut v2490: u32 = v2486.wrapping_add(v2489);
    let mut v2491: u32 = v2486 & v2489;
    let mut v2492: u32 = v2491 << 1 as u64;
    let mut v2493: u32 = v2492 & 391857920u32;
    let mut v2494: u32 = v2491.wrapping_sub(v2493);
    let mut v2495: u32 = v2490 ^ 2128936815u32;
    let mut v2496: u32 = v2490 << 1 as u64;
    let mut v2497: u32 = v2496 & 4257873630u32;
    let mut v2498: u32 = v2497.wrapping_add(v2495);
    let mut v2499: u32 = v2494 << 1 as u64;
    let mut v2500: u32 = v2499.wrapping_add(391857920u32);
    let mut v2501: u32 = v2500 ^ 3903109374u32;
    let mut v2502: u32 = v2501.wrapping_add(2u32);
    let mut v2503: u32 = v2502 ^ 2147090287u32;
    let mut v2504: u32 = v2498.wrapping_add(v2503);
    let mut v2505: u32 = (v2468 as u64 >> 16 as u64)
        as u32;
    let mut v2506: u32 = v2505 & 255u32;
    let mut v2507: u32 = v2506 ^ 33u32;
    let mut v2508: u32 = v2468 & 255u32;
    let mut v2509: u32 = (v2468 as u64 >> 8 as u64)
        as u32;
    let mut v2510: u32 = v2509 & 255u32;
    let mut v2511: u64 = v2510 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1010, v2511);
    let mut v2513: u32 = (v2468 as u64 >> 15 as u64)
        as u32;
    let mut v2514: u32 = v2513 & 440u32;
    let mut v2515: u32 = v2507.wrapping_sub(v2514);
    let mut v2516: u32 = v2502 << 1 as u64;
    let mut v2517: u32 = v2516 & 4294180572u32;
    let mut v2518: u32 = v2504.wrapping_add(v2517);
    let mut v2519: u32 = v2518 << 1 as u64;
    let mut v2520: u32 = v2519.wrapping_add(37880388u32);
    let mut v2521: u32 = v2520 & 2932455178u32;
    let mut v2522: u32 = v2508 ^ 194u32;
    let mut v2523: u32 = v2522 << 1 as u64;
    let mut v2524: u32 = v2523 & 456u32;
    let mut v2525: u32 = v2522.wrapping_add(1177602276u32);
    let mut v2526: u32 = v2525.wrapping_sub(v2524);
    let mut v2527: u32 = v2526 ^ 50186980u32;
    let mut v2528: u32 = v2527 << 1 as u64;
    let mut v2529: u32 = v2528 & 2299534580u32;
    let mut v2530: u32 = v2527.wrapping_add(2006457978u32);
    let mut v2531: u32 = v2530.wrapping_sub(v2529);
    let mut v2532: u32 = v2531 ^ 861215843u32;
    let mut v2533: u64 = v2532 as u64;
    let mut v2534: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1281);
    let mut v2535: u64 = v2533 << 2 as u64;
    let mut v2536: u64 = v2535.wrapping_add(v2534);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2536);
    let mut v2538: u64 = temari_payload_read_sized::<4>(ctx, v2536);
    let mut v2539: u32 = v2538 as u32;
    let mut v2540: u64 = v2533 << 1 as u64;
    let mut v2541: u64 = v2540 & (3755308638 as u64);
    let mut v2542: u64 = v2533
        ^ (144700545143489744 as u64);
    let mut v2543: u32 = (v2480 as u64 >> 24 as u64)
        as u32;
    let mut v2544: u32 = v2543 ^ 8u32;
    let mut v2545: u64 = v2544 as u64;
    let mut v2546: u64 = v2533.wrapping_add(v2545);
    let mut v2547: u64 = v2546.wrapping_add(v2542);
    let mut v2548: u64 = v2547.wrapping_sub(v2541);
    let mut v2549: u64 = v2548 << 2 as u64;
    let mut v2550: u64 = v2545
        ^ (2023629371142832777 as u64);
    let mut v2551: u32 = v2543 << 1 as u64;
    let mut v2552: u32 = v2551 & 236u32;
    let mut v2553: u64 = v2552 as u64;
    let mut v2554: u64 = v2550.wrapping_sub(v2553);
    let mut v2555: u64 = v2534
        .wrapping_add(17867941893135592640 as u64);
    let mut v2556: u64 = v2555.wrapping_add(v2549);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2556);
    let mut v2558: u32 = v2518.wrapping_add(1485167783u32);
    let mut v2559: u32 = v2558.wrapping_sub(v2521);
    let mut v2560: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550136 as u64);
    let mut v2561: u64 = temari_payload_read_sized::<4>(ctx, v2560);
    let mut v2562: u32 = v2561 as u32;
    let mut v2563: u32 = v2559 ^ v2562;
    let mut v2564: u64 = v2563 as u64;
    let mut v2565: u32 = (v2563 as u64 >> 8 as u64)
        as u32;
    let mut v2566: u32 = v2565 & 255u32;
    let mut v2567: u32 = v2566 ^ 185u32;
    let mut v2568: u32 = v2567 << 1 as u64;
    let mut v2569: u32 = v2568 & 252u32;
    let mut v2570: u32 = v2567.wrapping_add(1915347582u32);
    let mut v2571: u32 = v2570.wrapping_sub(v2569);
    let mut v2572: u32 = v2571 ^ 369157175u32;
    let mut v2573: u32 = v2572 << 1 as u64;
    let mut v2574: u32 = v2573 & 135266968u32;
    let mut v2575: u32 = v2572.wrapping_add(80499020u32);
    let mut v2576: u32 = v2575.wrapping_sub(v2574);
    let mut v2577: u32 = v2576 ^ 1625642828u32;
    let mut v2578: u64 = v2577 as u64;
    let mut v2579: u64 = v2554.wrapping_add(v2578);
    let mut v2580: u64 = v2579 << 2 as u64;
    let mut v2581: u64 = v2578 << 1 as u64;
    let mut v2582: u64 = v2581 & (3216767484 as u64);
    let mut v2583: u64 = v2578
        ^ (2311948803980264193 as u64);
    let mut v2584: u64 = temari_payload_read_sized::<4>(ctx, v2556);
    let mut v2585: u32 = v2584 as u32;
    let mut v2586: u64 = v2556
        .wrapping_add(10352226589138220508 as u64);
    let mut v2587: u64 = v2586.wrapping_add(v2580);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2587);
    let mut v2589: u32 = v2563 & 255u32;
    temari_payload_write_sized::<8>(ctx, (*s).v1411, v2564);
    let mut v2591: u32 = v2589 ^ 148u32;
    let mut v2592: u32 = v2591 << 1 as u64;
    let mut v2593: u32 = v2592 & 110u32;
    let mut v2594: u32 = v2591.wrapping_add(1634834231u32);
    let mut v2595: u32 = v2594.wrapping_sub(v2593);
    let mut v2596: u32 = v2595 ^ 625323815u32;
    let mut v2597: u32 = v2596 << 1 as u64;
    let mut v2598: u32 = v2597 & 138950656u32;
    let mut v2599: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2539 as u64
    } else {
        (v2539 as u64)
            << (16 as u64 & 31 as u64)
            | v2539 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2600: u32 = v2596.wrapping_add(900701184u32);
    let mut v2601: u32 = v2600.wrapping_sub(v2598);
    let mut v2602: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549896 as u64);
    let mut v2603: u64 = temari_payload_read_sized::<4>(ctx, v2602);
    let mut v2604: u32 = v2603 as u32;
    let mut v2605: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2585 as u64
    } else {
        (v2585 as u64)
            << (8 as u64 & 31 as u64)
            | v2585 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2606: u32 = v2601 ^ 1906025610u32;
    let mut v2607: u64 = v2606 as u64;
    let mut v2608: u64 = v2583.wrapping_add(v2607);
    let mut v2609: u64 = v2608.wrapping_sub(v2582);
    let mut v2610: u64 = v2609 << 2 as u64;
    let mut v2611: u64 = v2607 << 1 as u64;
    let mut v2612: u64 = v2611 & (1953430896 as u64);
    let mut v2613: u64 = v2607
        ^ (754353247992971591 as u64);
    let mut v2614: u32 = (v2480 as u64 >> 8 as u64)
        as u32;
    let mut v2615: u32 = v2614 & 255u32;
    let mut v2616: u32 = v2480 & 255u32;
    let mut v2617: u64 = temari_payload_read_sized::<4>(ctx, v2587);
    let mut v2618: u32 = v2617 as u32;
    let mut v2619: u64 = v2587
        .wrapping_add(9198948857788494844 as u64);
    let mut v2620: u64 = v2619.wrapping_add(v2610);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2620);
    let mut v2622: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2618 as u64
    } else {
        (v2618 as u64)
            << (24 as u64 & 31 as u64)
            | v2618 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2623: u32 = v2605 ^ v2599;
    let mut v2624: u32 = v2623 ^ v2604;
    let mut v2625: u32 = v2624 ^ v2622;
    let mut v2626: u64 = v2625 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v920, v2626);
    let mut v2628: u32 = (v2563 as u64 >> 24 as u64)
        as u32;
    let mut v2629: u32 = v2628 ^ 100u32;
    let mut v2630: u64 = v2629 as u64;
    let mut v2631: u64 = v2613.wrapping_add(v2630);
    let mut v2632: u64 = v2631.wrapping_sub(v2612);
    let mut v2633: u64 = v2632 << 2 as u64;
    let mut v2634: u64 = v2630
        ^ (81348604916177808 as u64);
    let mut v2635: u32 = v2629 << 1 as u64;
    let mut v2636: u32 = v2635 & 222u32;
    let mut v2637: u64 = v2636 as u64;
    let mut v2638: u64 = v2634.wrapping_sub(v2637);
    let mut v2639: u64 = temari_payload_read_sized::<4>(ctx, v2620);
    let mut v2640: u32 = v2639 as u32;
    let mut v2641: u64 = v2633
        .wrapping_add(15429331081737665252 as u64);
    let mut v2642: u64 = v2641.wrapping_add(v2620);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2642);
    let mut v2644: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1010);
    let mut v2645: u32 = v2644 as u32;
    let mut v2646: u32 = v2645 ^ 22u32;
    let mut v2647: u32 = v2646 << 1 as u64;
    let mut v2648: u32 = v2647 & 238u32;
    let mut v2649: u32 = v2646.wrapping_add(76367735u32);
    let mut v2650: u32 = v2649.wrapping_sub(v2648);
    let mut v2651: u32 = v2650 ^ 9193343u32;
    let mut v2652: u32 = v2651 << 1 as u64;
    let mut v2653: u32 = v2652 & 134242048u32;
    let mut v2654: u32 = v2651.wrapping_add(510406528u32);
    let mut v2655: u32 = v2654.wrapping_sub(v2653);
    let mut v2656: u32 = v2615 ^ 113u32;
    let mut v2657: u32 = v2656 << 1 as u64;
    let mut v2658: u32 = v2657 & 44u32;
    let mut v2659: u32 = v2656.wrapping_add(52842006u32);
    let mut v2660: u32 = v2659.wrapping_sub(v2658);
    let mut v2661: u32 = v2660 ^ 27733718u32;
    let mut v2662: u32 = v2661 << 1 as u64;
    let mut v2663: u32 = v2662 & 83937266u32;
    let mut v2664: u32 = v2661.wrapping_add(1185608697u32);
    let mut v2665: u32 = v2664.wrapping_sub(v2663);
    let mut v2666: u32 = v2655 ^ 443363233u32;
    let mut v2667: u64 = v2666 as u64;
    let mut v2668: u64 = v2638.wrapping_add(v2667);
    let mut v2669: u64 = v2668 << 2 as u64;
    let mut v2670: u64 = v2667
        ^ (3212585032065881154 as u64);
    let mut v2671: u32 = v2666 << 1 as u64;
    let mut v2672: u32 = v2671 & 1643370362u32;
    let mut v2673: u64 = v2672 as u64;
    let mut v2674: u64 = temari_payload_read_sized::<4>(ctx, v2642);
    let mut v2675: u32 = v2674 as u32;
    let mut v2676: u64 = v2669
        .wrapping_add(18121349654044840384 as u64);
    let mut v2677: u64 = v2676.wrapping_add(v2642);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2677);
    let mut v2679: u32 = v2665 ^ 1143706613u32;
    let mut v2680: u64 = v2679 as u64;
    let mut v2681: u64 = v2670.wrapping_add(v2680);
    let mut v2682: u64 = v2681.wrapping_sub(v2673);
    let mut v2683: u64 = v2682 << 2 as u64;
    let mut v2684: u64 = v2680 << 1 as u64;
    let mut v2685: u64 = v2684 & (4022302718 as u64);
    let mut v2686: u64 = v2680
        ^ (3840216639872189440 as u64);
    let mut v2687: u32 = (v2468 as u64 >> 24 as u64)
        as u32;
    let mut v2688: u64 = temari_payload_read_sized::<4>(ctx, v2677);
    let mut v2689: u64 = v2688 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1010, v2689);
    let mut v2691: u64 = v2683
        .wrapping_add(5596403945446027000 as u64);
    let mut v2692: u64 = v2691.wrapping_add(v2677);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2692);
    let mut v2694: u32 = v2687 ^ 52u32;
    let mut v2695: u64 = v2694 as u64;
    let mut v2696: u64 = v2686.wrapping_add(v2695);
    let mut v2697: u64 = v2696.wrapping_sub(v2685);
    let mut v2698: u64 = v2697 << 2 as u64;
    let mut v2699: u64 = temari_payload_read_sized::<4>(ctx, v2692);
    let mut v2700: u32 = v2699 as u32;
    let mut v2701: u64 = v2695 << 2 as u64;
    let mut v2702: u64 = v2698
        .wrapping_add(3085877514220793856 as u64);
    let mut v2703: u64 = v2702.wrapping_add(v2692);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2703);
    let mut v2705: u64 = v2703.wrapping_sub(v2701);
    let mut v2706: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1823);
    let mut v2707: u32 = v2706 as u32;
    let mut v2708: u32 = (v2707 as u64 >> 16 as u64)
        as u32;
    let mut v2709: u32 = v2708 & 255u32;
    let mut v2710: u32 = v2709 ^ 170u32;
    let mut v2711: u32 = v2710 << 1 as u64;
    let mut v2712: u32 = v2711 & 186u32;
    let mut v2713: u32 = v2710.wrapping_add(2169763421u32);
    let mut v2714: u32 = v2713.wrapping_sub(v2712);
    let mut v2715: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2675 as u64
    } else {
        (v2675 as u64)
            << (8 as u64 & 31 as u64)
            | v2675 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2716: u32 = v2714 ^ 165408925u32;
    let mut v2717: u32 = v2716 << 1 as u64;
    let mut v2718: u32 = v2717 & 17826568u32;
    let mut v2719: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2700 as u64
    } else {
        (v2700 as u64)
            << (24 as u64 & 31 as u64)
            | v2700 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2720: u32 = v2716.wrapping_add(3334347140u32);
    let mut v2721: u32 = v2720.wrapping_sub(v2718);
    let mut v2722: u32 = v2719 ^ v2715;
    let mut v2723: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2640 as u64
    } else {
        (v2640 as u64)
            << (16 as u64 & 31 as u64)
            | v2640 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2724: u64 = temari_payload_read_sized::<4>(ctx, v2703);
    let mut v2725: u32 = v2724 as u32;
    let mut v2726: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2725 as u64
    } else {
        (v2725 as u64)
            << (8 as u64 & 31 as u64)
            | v2725 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2727: u32 = v2726 ^ v2723;
    let mut v2728: u32 = v2727 & 1352866437u32;
    let mut v2729: u32 = v2728 ^ 2167297u32;
    let mut v2730: u32 = v2729 << 1 as u64;
    let mut v2731: u32 = v2730 & 4456450u32;
    let mut v2732: u32 = v2729.wrapping_add(23987467u32);
    let mut v2733: u32 = v2732.wrapping_sub(v2731);
    let mut v2734: u32 = v2733 ^ 35857227u32;
    let mut v2735: u32 = v2734 << 1 as u64;
    let mut v2736: u32 = v2735 & 3507754832u32;
    let mut v2737: u32 = v2734.wrapping_add(1753926568u32);
    let mut v2738: u32 = v2737.wrapping_sub(v2736);
    let mut v2739: u32 = v2727 & 2942100858u32;
    let mut v2740: u32 = v2739 ^ 21792042u32;
    let mut v2741: u32 = v2740 << 1 as u64;
    let mut v2742: u32 = v2741 & 8912928u32;
    let mut v2743: u32 = v2740.wrapping_add(4458645u32);
    let mut v2744: u32 = v2743.wrapping_sub(v2742);
    let mut v2745: u32 = v2744 ^ 330903u32;
    let mut v2746: u32 = v2745 << 1 as u64;
    let mut v2747: u32 = v2746 & 3829519028u32;
    let mut v2748: u32 = v2745.wrapping_add(1914894683u32);
    let mut v2749: u32 = v2748.wrapping_sub(v2747);
    let mut v2750: u32 = v2738 ^ 1810300905u32;
    let mut v2751: u32 = v2749 ^ 1932490867u32;
    let mut v2752: u32 = v2751 | v2750;
    let mut v2753: u32 = v2752 << 1 as u64;
    let mut v2754: u32 = v2753 & 2131136890u32;
    let mut v2755: u32 = v2752.wrapping_add(1065568445u32);
    (*s).v2756 = v2755.wrapping_sub(v2754);
    let mut v2757: u32 = (v2480 as u64 >> 16 as u64)
        as u32;
    let mut v2758: u32 = v2757 & 255u32;
    let mut v2759: u32 = v2758 ^ 103u32;
    let mut v2760: u32 = v2759 << 1 as u64;
    let mut v2761: u32 = v2760 & 42u32;
    let mut v2762: u32 = v2759.wrapping_add(6401557u32);
    let mut v2763: u32 = v2762.wrapping_sub(v2761);
    let mut v2764: u32 = v2763 ^ 78182940u32;
    let mut v2765: u32 = v2764 << 1 as u64;
    let mut v2766: u32 = v2765 & 25176242u32;
    let mut v2767: u32 = v2764.wrapping_add(167130201u32);
    let mut v2768: u32 = v2767.wrapping_sub(v2766);
    let mut v2769: u32 = v2721 ^ 1312169884u32;
    let mut v2770: u64 = v2769 as u64;
    let mut v2771: u64 = v2770 << 2 as u64;
    let mut v2772: u64 = v2705.wrapping_add(v2771);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2772);
    let mut v2774: u64 = temari_payload_read_sized::<4>(ctx, (*s).v920);
    let mut v2775: u64 = temari_payload_read_sized::<4>(ctx, v2772);
    let mut v2776: u64 = v2775 ^ v2774;
    let mut v2777: u64 = v2776 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v920, v2777);
    let mut v2779: u64 = v2770 << 1 as u64;
    let mut v2780: u64 = v2779 & (2030029416 as u64);
    let mut v2781: u64 = v2770
        ^ (1174322636285549259 as u64);
    let mut v2782: u32 = v2768 ^ 222257243u32;
    let mut v2783: u64 = v2782 as u64;
    let mut v2784: u64 = v2770.wrapping_add(v2783);
    let mut v2785: u64 = v2784.wrapping_add(v2781);
    let mut v2786: u64 = v2785.wrapping_sub(v2780);
    let mut v2787: u64 = v2786 << 2 as u64;
    let mut v2788: u32 = (v2707 as u64 >> 8 as u64)
        as u32;
    let mut v2789: u32 = v2788 & 255u32;
    let mut v2790: u32 = v2789 ^ 90u32;
    let mut v2791: u32 = v2790 << 1 as u64;
    let mut v2792: u32 = v2791 & 390u32;
    let mut v2793: u32 = v2790.wrapping_add(51378115u32);
    let mut v2794: u32 = v2793.wrapping_sub(v2792);
    let mut v2795: u32 = v2794 ^ 1013707u32;
    let mut v2796: u32 = v2795 << 1 as u64;
    let mut v2797: u32 = v2796 & 67111232u32;
    let mut v2798: u32 = v2795.wrapping_add(369566880u32);
    let mut v2799: u32 = v2798.wrapping_sub(v2797);
    let mut v2800: u64 = v2783 << 1 as u64;
    let mut v2801: u64 = v2800 & (4294966630 as u64);
    let mut v2802: u64 = v2783
        ^ (3099620173162742092 as u64);
    let mut v2803: u64 = v2802.wrapping_sub(v2801);
    let mut v2804: u64 = v2787
        .wrapping_add(13749453528567354580 as u64);
    let mut v2805: u64 = v2804.wrapping_add(v2705);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2805);
    let mut v2807: u32 = v2799 ^ 352822311u32;
    let mut v2808: u64 = v2807 as u64;
    let mut v2809: u64 = v2803.wrapping_add(v2808);
    let mut v2810: u64 = v2809 << 2 as u64;
    let mut v2811: u32 = v2707 & 255u32;
    let mut v2812: u32 = v2811 ^ 42u32;
    let mut v2813: u32 = v2812 << 1 as u64;
    let mut v2814: u32 = v2813 & 356u32;
    let mut v2815: u32 = v2812.wrapping_add(3301945010u32);
    let mut v2816: u32 = v2815.wrapping_sub(v2814);
    let mut v2817: u32 = v2816 ^ 1954516659u32;
    let mut v2818: u32 = v2817 << 1 as u64;
    let mut v2819: u32 = v2818 & 1614808156u32;
    let mut v2820: u32 = v2817.wrapping_add(2960001582u32);
    let mut v2821: u32 = v2820.wrapping_sub(v2819);
    let mut v2822: u64 = v2808 << 1 as u64;
    let mut v2823: u64 = v2822 & (3997874362 as u64);
    let mut v2824: u64 = v2808
        ^ (86242754473665442 as u64);
    let mut v2825: u64 = temari_payload_read_sized::<4>(ctx, v2805);
    (*s).v2826 = v2825 as u32;
    let mut v2827: u64 = v2810
        .wrapping_add(6048263381058583248 as u64);
    let mut v2828: u64 = v2827.wrapping_add(v2805);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2828);
    let mut v2830: u32 = v2821 ^ 14559918u32;
    let mut v2831: u64 = v2830 as u64;
    let mut v2832: u64 = v2824.wrapping_add(v2831);
    let mut v2833: u64 = v2832.wrapping_sub(v2823);
    let mut v2834: u64 = v2833 << 2 as u64;
    let mut v2835: u64 = v2831
        ^ (2817391630281802256 as u64);
    let mut v2836: u32 = v2830 << 1 as u64;
    let mut v2837: u32 = v2836 & 399113182u32;
    let mut v2838: u64 = v2837 as u64;
    let mut v2839: u64 = temari_payload_read_sized::<4>(ctx, v2828);
    let mut v2840: u32 = v2839 as u32;
    let mut v2841: u64 = v2834
        .wrapping_add(18101773055814889848 as u64);
    let mut v2842: u64 = v2841.wrapping_add(v2828);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2842);
    let mut v2844: u32 = v2515.wrapping_add(280653020u32);
    let mut v2845: u32 = v2844 ^ 26750676u32;
    let mut v2846: u32 = v2515 << 1 as u64;
    let mut v2847: u32 = v2846.wrapping_add(440u32);
    let mut v2848: u32 = v2847 & 594u32;
    (*s).v2849 = (if 24 as u64 & 31 as u64
        == 0 as u64
    {
        v2840 as u64
    } else {
        (v2840 as u64)
            << (24 as u64 & 31 as u64)
            | v2840 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2850: u64 = temari_payload_read_sized::<4>(ctx, v2842);
    let mut v2851: u32 = v2850 as u32;
    let mut v2852: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2851 as u64
    } else {
        (v2851 as u64)
            << (16 as u64 & 31 as u64)
            | v2851 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2853: u32 = v2722 ^ v2852;
    let mut v2854: u32 = v2616 ^ 214u32;
    let mut v2855: u32 = v2854 << 1 as u64;
    let mut v2856: u32 = v2855 & 292u32;
    let mut v2857: u32 = v2854.wrapping_add(3529362u32);
    let mut v2858: u32 = v2857.wrapping_sub(v2856);
    let mut v2859: u32 = v2858 ^ 1440439u32;
    let mut v2860: u32 = v2859 << 1 as u64;
    let mut v2861: u32 = v2860 & 17944u32;
    let mut v2862: u32 = v2859.wrapping_add(713553676u32);
    let mut v2863: u32 = v2862.wrapping_sub(v2861);
    let mut v2864: u32 = v2845.wrapping_add(80853289u32);
    let mut v2865: u32 = v2864.wrapping_sub(v2848);
    let mut v2866: u32 = v2865 ^ 368311065u32;
    let mut v2867: u64 = v2866 as u64;
    let mut v2868: u64 = v2835.wrapping_add(v2867);
    let mut v2869: u64 = v2868.wrapping_sub(v2838);
    let mut v2870: u64 = v2869 << 2 as u64;
    let mut v2871: u64 = v2867 << 1 as u64;
    let mut v2872: u64 = v2871 & (4272947132 as u64);
    let mut v2873: u64 = v2867
        ^ (170717047287185441 as u64);
    let mut v2874: u64 = v2873.wrapping_sub(v2872);
    let mut v2875: u64 = v2870
        .wrapping_add(7177177552582342592 as u64);
    let mut v2876: u64 = v2875.wrapping_add(v2842);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2876);
    let mut v2878: u32 = v2863 ^ 715642628u32;
    let mut v2879: u64 = v2878 as u64;
    let mut v2880: u64 = v2874.wrapping_add(v2879);
    let mut v2881: u64 = v2880 << 2 as u64;
    let mut v2882: u64 = temari_payload_read_sized::<4>(ctx, v2876);
    let mut v2883: u32 = v2882 as u32;
    (*s).v2884 = v2853 ^ v2883;
    let mut v2885: u64 = v2879
        ^ (1603581924066986009 as u64);
    let mut v2886: u32 = v2878 << 1 as u64;
    let mut v2887: u32 = v2886 & 1870655436u32;
    let mut v2888: u64 = v2887 as u64;
    let mut v2889: u64 = v2885.wrapping_sub(v2888);
    let mut v2890: u64 = v2881
        .wrapping_add(17763875884560809852 as u64);
    let mut v2891: u64 = v2890.wrapping_add(v2876);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, v2891);
    let mut v2893: u32 = (v2707 as u64 >> 24 as u64)
        as u32;
    let mut v2894: u32 = v2893 ^ 121u32;
    let mut v2895: u64 = v2894 as u64;
    let mut v2896: u64 = v2889.wrapping_add(v2895);
    let mut v2897: u64 = v2896 << 2 as u64;
    let mut v2898: u64 = v2895
        ^ (24911725417605156 as u64);
    let mut v2899: u32 = v2894 << 1 as u64;
    let mut v2900: u32 = v2899 & 438u32;
    let mut v2901: u64 = v2900 as u64;
    (*s).v2902 = v2898.wrapping_sub(v2901);
    let mut v2903: u64 = temari_payload_read_sized::<4>(ctx, v2891);
    (*s).v2904 = v2903 as u32;
    let mut v2905: u64 = v2897
        .wrapping_add(12032416377441607580 as u64);
    (*s).v2906 = v2905.wrapping_add(v2891);
    temari_payload_write_sized::<8>(ctx, (*s).v1271, (*s).v2906);
    let mut v2908: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1411);
    let mut v2909: u32 = v2908 as u32;
    let mut v2910: u32 = (v2909 as u64 >> 16 as u64)
        as u32;
    let mut v2911: u32 = v2910 & 255u32;
    let mut v2912: u32 = v2911 ^ 107u32;
    let mut v2913: u32 = v2912 << 1 as u64;
    let mut v2914: u32 = v2913 & 64u32;
    let mut v2915: u32 = v2912.wrapping_add(885038880u32);
    let mut v2916: u32 = v2915.wrapping_sub(v2914);
    let mut v2917: u32 = v2916 ^ 363435778u32;
    let mut v2918: u32 = v2917 << 1 as u64;
    let mut v2919: u32 = v2918 & 8535570u32;
    let mut v2920: u32 = v2917.wrapping_add(1212489481u32);
    (*s).v2921 = v2920.wrapping_sub(v2919);
    (*s).v2922 = temari_payload_read_sized::<8>(ctx, (*s).v973);
    let mut v2923: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1276);
    (*s).v2924 = v2923 << 1 as u64;
    return 2 as u32;
}

