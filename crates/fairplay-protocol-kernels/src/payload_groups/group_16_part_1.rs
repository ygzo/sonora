#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_43ad19_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_43ad19_chunk_1(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_43ad19_state,
) -> u32 {
    let mut v1449: u64 = (*s).v1448.wrapping_add((*s).v978);
    let mut v1450: u64 = temari_payload_read_sized::<4>(ctx, v1449);
    let mut v1451: u32 = v1450 as u32;
    let mut v1452: u32 = v1451 ^ 488623530u32;
    let mut v1453: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1452 as u64
    } else {
        (v1452 as u64)
            << (16 as u64 & 31 as u64)
            | v1452 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1454: u32 = (*s).v1421.wrapping_add(2650001031u32);
    let mut v1455: u32 = v1454.wrapping_sub((*s).v1423);
    let mut v1456: u32 = ((*s).v1375 as u64 >> 2 as u64)
        as u32;
    let mut v1457: u32 = ((*s).v1375 as u64 >> 1 as u64)
        as u32;
    let mut v1458: u32 = (*s).v1375 & 1053265098u32;
    let mut v1459: u32 = v1457.wrapping_sub(v1458);
    let mut v1460: u32 = v1459.wrapping_add(526632549u32);
    let mut v1461: u32 = v1457 & 780309016u32;
    let mut v1462: u32 = v1455 ^ 144204936u32;
    let mut v1463: u64 = v1462 as u64;
    let mut v1464: u64 = v1463 << 2 as u64;
    let mut v1465: u64 = v1464.wrapping_add((*s).v978);
    let mut v1466: u64 = temari_payload_read_sized::<4>(ctx, v1465);
    let mut v1467: u32 = v1466 as u32;
    let mut v1468: u32 = v1467 & 32768u32;
    let mut v1469: u32 = v1468 << 1 as u64;
    let mut v1470: u32 = 65536u32.wrapping_sub(v1469);
    let mut v1471: u32 = v1470 ^ 1073729535u32;
    let mut v1472: u32 = v1471.wrapping_sub(v1468);
    let mut v1473: u32 = v1472.wrapping_add(3489691019u32);
    let mut v1474: u32 = v1467 & 4294934527u32;
    let mut v1475: u32 = v1474 ^ 1781951218u32;
    let mut v1476: u32 = v1475 << 1 as u64;
    let mut v1477: u32 = v1476 & 17964938u32;
    let mut v1478: u32 = v1475.wrapping_add(9015237u32);
    let mut v1479: u32 = v1478.wrapping_sub(v1477);
    let mut v1480: u32 = v1479 ^ 34060119u32;
    let mut v1481: u32 = v1480 << 1 as u64;
    let mut v1482: u32 = v1481 & 571032828u32;
    let mut v1483: u32 = v1480.wrapping_add(285516414u32);
    let mut v1484: u32 = v1483.wrapping_sub(v1482);
    let mut v1485: u64 = (*s).v1425
        ^ (2919235584 as u64);
    let mut v1486: u64 = v1485
        .wrapping_mul(2863311531 as u64);
    let mut v1487: u64 = v1486 >> 58 as u64;
    let mut v1488: u64 = v1487 ^ (1987308253 as u64);
    let mut v1489: u64 = v1487 << 1 as u64;
    let mut v1490: u64 = v1489 & (58 as u64);
    let mut v1491: u64 = v1490.wrapping_add(v1488);
    let mut v1492: u64 = (*s).v1425 >> 24 as u64;
    let mut v1493: u64 = v1492 ^ (4277247817 as u64);
    let mut v1494: u64 = (*s).v1424 >> 23 as u64;
    let mut v1495: u64 = v1494 & (462 as u64);
    let mut v1496: u64 = v1495 ^ (332 as u64);
    let mut v1497: u64 = v1493.wrapping_add(v1496);
    let mut v1498: u32 = v1497 as u32;
    let mut v1499: u32 = v1498.wrapping_add(17719321u32);
    let mut v1500: u64 = v1499 as u64;
    let mut v1501: u64 = v1500
        .wrapping_mul(2863311531 as u64);
    let mut v1502: u64 = v1501 >> 33 as u64;
    let mut v1503: u32 = v1502 as u32;
    let mut v1504: u32 = v1503 & 2147483646u32;
    let mut v1505: u32 = v1504.wrapping_mul(4294967293u32);
    let mut v1506: u32 = v1505.wrapping_add(v1499);
    let mut v1507: u32 = v1506 << 1 as u64;
    let mut v1508: u32 = v1507 & 8u32;
    let mut v1509: u32 = v1506.wrapping_sub(v1508);
    let mut v1510: u32 = v1509.wrapping_add(1137928156u32);
    let mut v1511: u64 = temari_payload_read_sized::<4>(ctx, (*s).v897);
    let mut v1512: u32 = v1511 as u32;
    let mut v1513: u32 = v1512 ^ 310999637u32;
    let mut v1514: u32 = (if 17 as u64
        & 31 as u64 == 0 as u64
    {
        v1513 as u64
    } else {
        (v1513 as u64)
            << (17 as u64 & 31 as u64)
            | v1513 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        17 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1515: u32 = v1514 ^ 2500655256u32;
    let mut v1516: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1515 as u64
    } else {
        (v1515 as u64)
            << (8 as u64 & 31 as u64)
            | v1515 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1517: u32 = v1456.wrapping_add(1463896332u32);
    let mut v1518: u32 = v1517.wrapping_sub(v1461);
    let mut v1519: u32 = v1473 ^ v1484;
    let mut v1520: u32 = v1519 ^ 1801222206u32;
    let mut v1521: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1520 as u64
    } else {
        (v1520 as u64)
            << (24 as u64 & 31 as u64)
            | v1520 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1522: u32 = v1460 ^ v1518;
    let mut v1523: u32 = v1522 ^ v1453;
    let mut v1524: u32 = v1523 ^ v1516;
    let mut v1525: u32 = v1524 ^ v1521;
    let mut v1526: u32 = v1525 ^ (*s).v1375;
    let mut v1527: u32 = v1491 as u32;
    let mut v1528: u32 = v1527.wrapping_mul(6u32);
    let mut v1529: u32 = v1527.wrapping_mul(12u32);
    let mut v1530: u32 = v1529.wrapping_add(1922104740u32);
    let mut v1531: u32 = v1530 & 2033205204u32;
    let mut v1532: u32 = v1528.wrapping_sub(v1531);
    let mut v1533: u32 = v1532.wrapping_add(1977654972u32);
    let mut v1534: u32 = v1533 & 254u32;
    let mut v1535: u32 = v1534 ^ 118u32;
    let mut v1536: u32 = v1535 << 1 as u64;
    let mut v1537: u32 = v1536 & 456u32;
    let mut v1538: u32 = v1535.wrapping_add(2111787748u32);
    let mut v1539: u32 = v1538.wrapping_sub(v1537);
    let mut v1540: u32 = v1539 ^ 499058536u32;
    let mut v1541: u32 = v1540 << 1 as u64;
    let mut v1542: u32 = v1541 & 1077939536u32;
    let mut v1543: u32 = v1540.wrapping_add(800468649u32);
    let mut v1544: u32 = v1543.wrapping_sub(v1542);
    let mut v1545: u32 = v1510 ^ 1137928156u32;
    let mut v1546: u32 = v1533 ^ 1016602602u32;
    let mut v1547: u32 = v1545 & v1546;
    let mut v1548: u32 = v1547 << 1 as u64;
    let mut v1549: u32 = v1548 & 571433844u32;
    let mut v1550: u32 = v1547.wrapping_sub(v1549);
    let mut v1551: u32 = v1550 << 1 as u64;
    let mut v1552: u32 = v1551.wrapping_add(1913611254u32);
    let mut v1553: u32 = v1552 ^ 1169724443u32;
    let mut v1554: u32 = v1552 << 1 as u64;
    let mut v1555: u32 = v1554 & 1869606872u32;
    let mut v1556: u32 = v1555 ^ 1678690248u32;
    let mut v1557: u32 = v1510 ^ v1544;
    let mut v1558: u32 = v1557 ^ 201661541u32;
    let mut v1559: u32 = v1553.wrapping_add(v1558);
    let mut v1560: u32 = v1559.wrapping_add(v1556);
    let mut v1561: u32 = v1560 << 1 as u64;
    let mut v1562: u32 = v1561.wrapping_add(277876774u32);
    let mut v1563: u32 = v1562 & 538995994u32;
    let mut v1564: u32 = v1560.wrapping_add(3629661856u32);
    let mut v1565: u32 = v1564.wrapping_sub(v1563);
    let mut v1566: u32 = v1565 ^ 269498025u32;
    let mut v1567: u64 = v1566 as u64;
    let mut v1568: u64 = v1567 << 2 as u64;
    let mut v1569: u64 = v1568.wrapping_add((*s).v1430);
    let mut v1570: u64 = temari_payload_read_sized::<4>(ctx, v1569);
    let mut v1571: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    let mut v1572: u64 = v1571
        .wrapping_add(18446744072981201730 as u64);
    let mut v1573: u32 = (v1526 as u64 >> 14 as u64)
        as u32;
    let mut v1574: u32 = v1573 & 1020u32;
    let mut v1575: u32 = v1574 ^ 180u32;
    let mut v1576: u64 = v1575 as u64;
    let mut v1577: u64 = v1572.wrapping_add(v1576);
    let mut v1578: u64 = temari_payload_read_sized::<4>(ctx, v1577);
    let mut v1579: u64 = v1578 & (4294959104 as u64);
    let mut v1580: u64 = v1570 << 32 as u64;
    let mut v1581: u64 = v1570 & (4294950912 as u64);
    let mut v1582: u64 = v1580 | v1581;
    let mut v1583: u64 = v1582 >> 14 as u64;
    let mut v1584: u32 = v1583 as u32;
    let mut v1585: u32 = v1584 ^ 3072118376u32;
    let mut v1586: u32 = v1585 << 2 as u64;
    let mut v1587: u32 = v1585 << 3 as u64;
    let mut v1588: u32 = v1587 & 586131992u32;
    let mut v1589: u64 = v1578 << 32 as u64;
    let mut v1590: u64 = v1589 | v1579;
    let mut v1591: u64 = v1590 >> 13 as u64;
    let mut v1592: u32 = v1591 as u32;
    let mut v1593: u32 = v1592 ^ 3141651579u32;
    let mut v1594: u32 = v1586.wrapping_add(293065998u32);
    let mut v1595: u32 = v1594.wrapping_sub(v1588);
    let mut v1596: u64 = (*s).v1447 << 1 as u64;
    let mut v1597: u64 = v1596 & (1492512620 as u64);
    let mut v1598: u64 = (*s)
        .v1447
        .wrapping_add(746256310 as u64);
    let mut v1599: u64 = v1598.wrapping_sub(v1597);
    let mut v1600: u32 = (v1526 as u64 >> 8 as u64)
        as u32;
    let mut v1601: u32 = v1600 & 255u32;
    let mut v1602: u64 = v1601 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v761, v1602);
    let mut v1604: u32 = v1526 & 255u32;
    let mut v1605: u64 = v1604 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v687, v1605);
    let mut v1607: u32 = (v1593 as u64 >> 1 as u64)
        as u32;
    let mut v1608: u32 = v1593 & 201027726u32;
    let mut v1609: u64 = v1599 ^ (746256310 as u64);
    let mut v1610: u64 = temari_payload_read_sized::<8>(ctx, (*s).v900);
    let mut v1611: u64 = v1610 & (31 as u64);
    let mut v1612: u64 = v1611 ^ (4 as u64);
    let mut v1613: u64 = v1609 << v1612;
    let mut v1614: u32 = v1613 as u32;
    let mut v1615: u32 = v1607.wrapping_sub(v1608);
    let mut v1616: u32 = v1615.wrapping_add(100513863u32);
    let mut v1617: u32 = (v1593 as u64 >> 2 as u64)
        as u32;
    let mut v1618: u32 = v1607 & 1600483840u32;
    let mut v1619: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v1620: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v1621: u64 = v1620
        .wrapping_add(18446744072930769706 as u64);
    let mut v1622: u64 = v1619 >> 6 as u64;
    let mut v1623: u64 = v1622 & (1020 as u64);
    let mut v1624: u64 = v1623 ^ (596 as u64);
    let mut v1625: u64 = v1624.wrapping_add(v1621);
    let mut v1626: u64 = temari_payload_read_sized::<4>(ctx, v1625);
    let mut v1627: u32 = v1626 as u32;
    let mut v1628: u32 = v1627 << 1 as u64;
    let mut v1629: u32 = v1628.wrapping_add(1544512038u32);
    let mut v1630: u32 = v1629 & 1910962174u32;
    let mut v1631: u32 = v1627.wrapping_add(653995282u32);
    let mut v1632: u32 = v1631.wrapping_sub(v1630);
    let mut v1633: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v1634: u64 = v1633 << 2 as u64;
    let mut v1635: u64 = v1634 & (1020 as u64);
    let mut v1636: u64 = v1635 ^ (792 as u64);
    let mut v1637: u64 = v1636.wrapping_add(v1621);
    let mut v1638: u64 = temari_payload_read_sized::<4>(ctx, v1637);
    let mut v1639: u32 = v1638 as u32;
    let mut v1640: u32 = v1639 << 1 as u64;
    let mut v1641: u32 = v1640.wrapping_add(1544512038u32);
    let mut v1642: u32 = v1641 & 1304358576u32;
    let mut v1643: u32 = v1639.wrapping_add(350693483u32);
    let mut v1644: u32 = v1643.wrapping_sub(v1642);
    let mut v1645: u64 = v1633 >> 22 as u64;
    let mut v1646: u64 = v1645 & (1020 as u64);
    let mut v1647: u64 = v1646 ^ (612 as u64);
    let mut v1648: u64 = v1647.wrapping_add(v1621);
    let mut v1649: u64 = temari_payload_read_sized::<4>(ctx, v1648);
    let mut v1650: u64 = v1649 << 1 as u64;
    let mut v1651: u64 = v1650
        .wrapping_add(1544512038 as u64);
    let mut v1652: u64 = v1651 & (1794396144 as u64);
    let mut v1653: u64 = v1649.wrapping_sub(v1652);
    let mut v1654: u32 = v1653 as u32;
    let mut v1655: u32 = v1654.wrapping_add(595712267u32);
    let mut v1656: u32 = v1617.wrapping_add(800241920u32);
    let mut v1657: u32 = v1656.wrapping_sub(v1618);
    let mut v1658: u32 = v1632 ^ 1233700387u32;
    let mut v1659: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1658 as u64
    } else {
        (v1658 as u64)
            << (24 as u64 & 31 as u64)
            | v1658 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1660: u32 = v1644 ^ 1470417540u32;
    let mut v1661: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1660 as u64
    } else {
        (v1660 as u64)
            << (16 as u64 & 31 as u64)
            | v1660 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1662: u32 = v1595 ^ v1584;
    let mut v1663: u32 = v1662 ^ 828283552u32;
    let mut v1664: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1663 as u64
    } else {
        (v1663 as u64)
            << (8 as u64 & 31 as u64)
            | v1663 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1665: u32 = v1657 ^ v1616;
    let mut v1666: u32 = v1665 ^ v1664;
    let mut v1667: u32 = v1666 ^ v1659;
    let mut v1668: u32 = v1667 ^ v1661;
    let mut v1669: u32 = v1668 ^ v1593;
    let mut v1670: u64 = v1669 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v897, v1670);
    let mut v1672: u64 = temari_payload_read_sized::<4>(ctx, (*s).v923);
    let mut v1673: u64 = temari_payload_read_sized::<4>(ctx, (*s).v683);
    let mut v1674: u32 = v1673 as u32;
    let mut v1675: u32 = (v1674 as u64 >> 16 as u64)
        as u32;
    let mut v1676: u32 = v1675 & 255u32;
    let mut v1677: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v1678: u64 = v1677
        .wrapping_add(18446744072932022513 as u64);
    let mut v1679: u64 = v1672 >> 14 as u64;
    let mut v1680: u64 = v1679 & (1020 as u64);
    let mut v1681: u64 = v1680 ^ (400 as u64);
    let mut v1682: u64 = v1678.wrapping_add(v1681);
    let mut v1683: u64 = temari_payload_read_sized::<4>(ctx, v1682);
    let mut v1684: u64 = v1683 & (4294950912 as u64);
    let mut v1685: u64 = v1683 << 32 as u64;
    let mut v1686: u64 = v1685 | v1684;
    let mut v1687: u64 = v1686 >> 14 as u64;
    let mut v1688: u32 = v1687 as u32;
    let mut v1689: u32 = v1688 ^ 3072118376u32;
    let mut v1690: u32 = v1689 << 3 as u64;
    let mut v1691: u32 = v1690 & 3319468416u32;
    let mut v1692: u32 = v1689 << 2 as u64;
    let mut v1693: u64 = temari_payload_read_sized::<8>(ctx, (*s).v761);
    let mut v1694: u64 = v1693 << 2 as u64;
    let mut v1695: u64 = v1694
        & (17179869180 as u64);
    let mut v1696: u64 = v1695 ^ (532 as u64);
    let mut v1697: u64 = v1696.wrapping_add(v1572);
    let mut v1698: u64 = temari_payload_read_sized::<4>(ctx, v1697);
    let mut v1699: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v1700: u64 = v1699
        .wrapping_add(18446744072930769706 as u64);
    let mut v1701: u64 = v1673 << 2 as u64;
    let mut v1702: u64 = v1701 & (1020 as u64);
    let mut v1703: u64 = v1702 ^ (836 as u64);
    let mut v1704: u64 = v1700.wrapping_add(v1703);
    let mut v1705: u64 = temari_payload_read_sized::<4>(ctx, v1704);
    let mut v1706: u64 = v1673 >> 22 as u64;
    let mut v1707: u64 = v1706 & (1020 as u64);
    let mut v1708: u64 = v1707 ^ (912 as u64);
    let mut v1709: u64 = v1708.wrapping_add(v1678);
    let mut v1710: u64 = temari_payload_read_sized::<4>(ctx, v1709);
    let mut v1711: u64 = v1710 & (4294950912 as u64);
    let mut v1712: u32 = v1705 as u32;
    let mut v1713: u32 = v1712 << 1 as u64;
    let mut v1714: u32 = v1713.wrapping_add(470770214u32);
    let mut v1715: u32 = v1714 & 334488354u32;
    let mut v1716: u32 = v1712.wrapping_add(4160725668u32);
    let mut v1717: u32 = v1716.wrapping_sub(v1715);
    let mut v1718: u64 = v1698 << 32 as u64;
    let mut v1719: u64 = v1698 & (4294959104 as u64);
    let mut v1720: u64 = v1718 | v1719;
    let mut v1721: u64 = v1720 >> 13 as u64;
    let mut v1722: u32 = v1721 as u32;
    let mut v1723: u32 = v1722 ^ 3141651579u32;
    let mut v1724: u32 = v1723 << 1 as u64;
    let mut v1725: u32 = v1724 & 730585080u32;
    let mut v1726: u32 = v1723.wrapping_add(365292540u32);
    let mut v1727: u32 = v1726.wrapping_sub(v1725);
    let mut v1728: u32 = (v1723 as u64 >> 1 as u64)
        as u32;
    let mut v1729: u32 = v1723 & 3146125694u32;
    let mut v1730: u32 = v1728.wrapping_sub(v1729);
    let mut v1731: u32 = v1730.wrapping_add(1573062847u32);
    let mut v1732: u32 = v1727 ^ v1731;
    let mut v1733: u32 = (v1723 as u64 >> 2 as u64)
        as u32;
    let mut v1734: u32 = v1728 & 269338246u32;
    let mut v1735: u32 = v1733.wrapping_add(1208410947u32);
    let mut v1736: u32 = v1735.wrapping_sub(v1734);
    let mut v1737: u32 = v1732 ^ v1736;
    let mut v1738: u64 = v1710 << 32 as u64;
    let mut v1739: u64 = v1738 | v1711;
    let mut v1740: u64 = v1739 >> 14 as u64;
    let mut v1741: u32 = v1740 as u32;
    let mut v1742: u32 = v1741 ^ 3072118376u32;
    let mut v1743: u32 = v1655 ^ 1140955684u32;
    let mut v1744: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1743 as u64
    } else {
        (v1743 as u64)
            << (8 as u64 & 31 as u64)
            | v1743 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1745: u32 = v1692.wrapping_add(1659734208u32);
    let mut v1746: u32 = v1745.wrapping_sub(v1691);
    let mut v1747: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1737 as u64
    } else {
        (v1737 as u64)
            << (24 as u64 & 31 as u64)
            | v1737 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1748: u32 = v1717 ^ 2022460493u32;
    let mut v1749: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1748 as u64
    } else {
        (v1748 as u64)
            << (16 as u64 & 31 as u64)
            | v1748 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1750: u32 = v1744 ^ v1746;
    let mut v1751: u32 = v1750 ^ v1749;
    let mut v1752: u32 = v1751 ^ v1747;
    let mut v1753: u32 = v1752 ^ v1689;
    let mut v1754: u64 = v1753 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v683, v1754);
    let mut v1756: u32 = v1742 << 3 as u64;
    let mut v1757: u32 = v1756 & 4101809320u32;
    let mut v1758: u32 = v1742 << 2 as u64;
    let mut v1759: u32 = v1758.wrapping_add(2050904660u32);
    let mut v1760: u32 = v1759.wrapping_sub(v1757);
    let mut v1761: u64 = temari_payload_read_sized::<4>(ctx, (*s).v693);
    let mut v1762: u64 = v1761 >> 14 as u64;
    let mut v1763: u64 = v1762 & (1020 as u64);
    let mut v1764: u64 = v1763 ^ (324 as u64);
    let mut v1765: u64 = v1764.wrapping_add(v1700);
    let mut v1766: u64 = temari_payload_read_sized::<4>(ctx, v1765);
    let mut v1767: u32 = v1766 as u32;
    let mut v1768: u32 = v1767 << 1 as u64;
    let mut v1769: u32 = v1768.wrapping_add(3691995686u32);
    let mut v1770: u32 = v1769 & 3323242554u32;
    let mut v1771: u32 = v1767.wrapping_add(1360135472u32);
    let mut v1772: u32 = v1771.wrapping_sub(v1770);
    let mut v1773: u32 = v1614 << 1 as u64;
    let mut v1774: u32 = v1773 & 1267911768u32;
    let mut v1775: u32 = v1614.wrapping_add(633955884u32);
    let mut v1776: u32 = v1775.wrapping_sub(v1774);
    let mut v1777: u64 = temari_payload_read_sized::<4>(ctx, (*s).v775);
    let mut v1778: u32 = v1777 as u32;
    let mut v1779: u32 = (v1778 as u64 >> 14 as u64)
        as u32;
    let mut v1780: u32 = v1779 ^ 52840u32;
    let mut v1781: u32 = v1776 ^ 633955884u32;
    let mut v1782: u32 = v1780 | v1781;
    let mut v1783: u32 = v1782 << 1 as u64;
    let mut v1784: u32 = v1783 & 1992024970u32;
    let mut v1785: u32 = v1782.wrapping_sub(v1784);
    let mut v1786: u32 = v1785.wrapping_add(996012485u32);
    let mut v1787: u32 = v1786 << 2 as u64;
    let mut v1788: u32 = v1787 ^ 3984049940u32;
    let mut v1789: u32 = v1788 << 1 as u64;
    let mut v1790: u32 = v1789 & 614443000u32;
    let mut v1791: u32 = v1788.wrapping_add(307221503u32);
    let mut v1792: u32 = v1791.wrapping_sub(v1790);
    let mut v1793: u64 = temari_payload_read_sized::<8>(ctx, (*s).v687);
    let mut v1794: u64 = v1793 << 2 as u64;
    let mut v1795: u64 = v1794
        & (17179869180 as u64);
    let mut v1796: u64 = v1795 ^ (608 as u64);
    let mut v1797: u64 = v1796.wrapping_add(v1700);
    let mut v1798: u64 = temari_payload_read_sized::<4>(ctx, v1797);
    let mut v1799: u64 = v1798 << 1 as u64;
    let mut v1800: u64 = v1799
        .wrapping_add(1544512038 as u64);
    let mut v1801: u64 = v1800 & (1144296554 as u64);
    let mut v1802: u64 = v1798.wrapping_sub(v1801);
    let mut v1803: u32 = v1802 as u32;
    let mut v1804: u32 = v1803.wrapping_add(270662472u32);
    let mut v1805: u32 = v1804 ^ 1398929385u32;
    let mut v1806: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1805 as u64
    } else {
        (v1805 as u64)
            << (16 as u64 & 31 as u64)
            | v1805 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1807: u32 = v1760 ^ v1741;
    let mut v1808: u32 = v1807 ^ 1511464442u32;
    let mut v1809: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1808 as u64
    } else {
        (v1808 as u64)
            << (8 as u64 & 31 as u64)
            | v1808 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1810: u32 = v1786 ^ v1792;
    let mut v1811: u32 = v1810 ^ 3190268924u32;
    let mut v1812: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1811 as u64
    } else {
        (v1811 as u64)
            << (24 as u64 & 31 as u64)
            | v1811 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1813: u32 = v1809 ^ v1772;
    let mut v1814: u32 = v1813 ^ v1806;
    let mut v1815: u32 = v1814 ^ v1812;
    let mut v1816: u32 = (v1526 as u64 >> 22 as u64)
        as u32;
    let mut v1817: u32 = v1816 & 1020u32;
    let mut v1818: u32 = v1817 ^ 776u32;
    let mut v1819: u64 = v1818 as u64;
    let mut v1820: u64 = v1700.wrapping_add(v1819);
    let mut v1821: u64 = temari_payload_read_sized::<4>(ctx, v1820);
    let mut v1822: u64 = v1821 << 1 as u64;
    let mut v1823: u64 = v1822
        .wrapping_add(3691995686 as u64);
    let mut v1824: u64 = v1823 & (3642713154 as u64);
    let mut v1825: u64 = v1821.wrapping_sub(v1824);
    let mut v1826: u32 = v1825 as u32;
    let mut v1827: u32 = v1826.wrapping_add(1519870772u32);
    let mut v1828: u32 = v1676 ^ 69u32;
    let mut v1829: u32 = v1828 << 1 as u64;
    let mut v1830: u32 = v1829 & 128u32;
    let mut v1831: u32 = v1828.wrapping_add(4760896u32);
    let mut v1832: u32 = v1831.wrapping_sub(v1830);
    let mut v1833: u32 = v1832 ^ 550272u32;
    let mut v1834: u32 = v1833 << 1 as u64;
    let mut v1835: u32 = v1834 & 68548u32;
    let mut v1836: u32 = v1833.wrapping_add(1512285666u32);
    let mut v1837: u32 = v1836.wrapping_sub(v1835);
    let mut v1838: u64 = temari_payload_read_sized::<8>(ctx, (*s).v928);
    let mut v1839: u64 = v1838 << 2 as u64;
    let mut v1840: u64 = v1839
        & (17179869180 as u64);
    let mut v1841: u64 = v1840 ^ (492 as u64);
    let mut v1842: u64 = v1841.wrapping_add(v1678);
    let mut v1843: u64 = temari_payload_read_sized::<4>(ctx, v1842);
    let mut v1844: u64 = v1843 << 18 as u64;
    let mut v1845: u64 = v1844 & (4294705152 as u64);
    let mut v1846: u64 = v1845 ^ (3072065536 as u64);
    let mut v1847: u64 = v1846 << 1 as u64;
    let mut v1848: u64 = v1847 & (3374317568 as u64);
    let mut v1849: u64 = v1846.wrapping_sub(v1848);
    let mut v1850: u32 = v1849 as u32;
    let mut v1851: u32 = v1850.wrapping_add(1687307639u32);
    let mut v1852: u32 = v1843 as u32;
    let mut v1853: u32 = (v1852 as u64 >> 14 as u64)
        as u32;
    let mut v1854: u32 = v1853 & 257010u32;
    let mut v1855: u32 = v1854 ^ 221584u32;
    let mut v1856: u32 = v1855 << 1 as u64;
    let mut v1857: u32 = v1856 & 394720u32;
    let mut v1858: u32 = v1855.wrapping_add(2976056053u32);
    let mut v1859: u32 = v1858.wrapping_sub(v1857);
    let mut v1860: u32 = v1859 ^ 1005071349u32;
    let mut v1861: u32 = v1860 << 1 as u64;
    let mut v1862: u32 = v1861 & 269499200u32;
    let mut v1863: u32 = v1860.wrapping_add(2823298477u32);
    let mut v1864: u32 = v1863.wrapping_sub(v1862);
    let mut v1865: u32 = v1851 & 2344353792u32;
    let mut v1866: u32 = v1865 ^ 2301624320u32;
    let mut v1867: u32 = v1851 << 1 as u64;
    let mut v1868: u32 = v1867 & 524288u32;
    let mut v1869: u32 = v1866.wrapping_sub(v1868);
    let mut v1870: u32 = v1869.wrapping_add(2416288811u32);
    let mut v1871: u32 = v1870 ^ 488943658u32;
    let mut v1872: u32 = v1871 << 1 as u64;
    let mut v1873: u32 = v1872 & 383395842u32;
    let mut v1874: u32 = v1871.wrapping_add(728700289u32);
    let mut v1875: u32 = v1874.wrapping_sub(v1873);
    let mut v1876: u32 = v1853 & 5133u32;
    let mut v1877: u32 = v1876 ^ 4105u32;
    let mut v1878: u32 = v1877 << 1 as u64;
    let mut v1879: u32 = v1878 & 2074u32;
    let mut v1880: u32 = v1877.wrapping_sub(v1879);
    let mut v1881: u32 = v1880.wrapping_add(68671u32);
    let mut v1882: u32 = v1881 ^ 4878u32;
    let mut v1883: u32 = v1880 << 1 as u64;
    let mut v1884: u32 = v1883.wrapping_add(137342u32);
    let mut v1885: u32 = v1884 & 236000u32;
    let mut v1886: u32 = v1864 ^ 583049053u32;
    let mut v1887: u32 = v1875 ^ 804127104u32;
    let mut v1888: u32 = v1887 | v1886;
    let mut v1889: u32 = v1888 << 1 as u64;
    let mut v1890: u32 = v1889 & 2168935506u32;
    let mut v1891: u32 = v1888.wrapping_add(1084467753u32);
    let mut v1892: u32 = v1891.wrapping_sub(v1890);
    let mut v1893: u32 = v1882.wrapping_add(63294704u32);
    let mut v1894: u32 = v1893.wrapping_sub(v1885);
    let mut v1895: u32 = v1894 ^ 63227840u32;
    let mut v1896: u32 = v1892 ^ 1084467753u32;
    let mut v1897: u32 = v1896 | v1895;
    let mut v1898: u32 = v1897 << 1 as u64;
    let mut v1899: u32 = v1898 & 424817806u32;
    let mut v1900: u32 = v1897.wrapping_add(212408903u32);
    let mut v1901: u32 = v1900.wrapping_sub(v1899);
    let mut v1902: u32 = v1851 & 1950351360u32;
    let mut v1903: u32 = v1902 ^ 4194304u32;
    let mut v1904: u32 = v1867 & 134217728u32;
    let mut v1905: u32 = v1903.wrapping_sub(v1904);
    let mut v1906: u32 = v1905.wrapping_add(84134136u32);
    let mut v1907: u32 = v1906 ^ 1229949438u32;
    let mut v1908: u32 = v1907 << 1 as u64;
    let mut v1909: u32 = v1908 & 806879744u32;
    let mut v1910: u32 = v1907.wrapping_add(406794696u32);
    let mut v1911: u32 = v1910.wrapping_sub(v1909);
    let mut v1912: u32 = v1901 ^ 212408903u32;
    let mut v1913: u32 = v1911 ^ 808677582u32;
    let mut v1914: u32 = v1912 | v1913;
    let mut v1915: u32 = v1914 << 1 as u64;
    let mut v1916: u32 = v1915 & 353018306u32;
    let mut v1917: u32 = v1914.wrapping_sub(v1916);
    let mut v1918: u32 = v1917.wrapping_add(176509153u32);
    let mut v1919: u32 = 786432u32.wrapping_sub(v1850);
    let mut v1920: u32 = v1919 & 524288u32;
    let mut v1921: u32 = 2108251638u32.wrapping_sub(v1920);
    let mut v1922: u32 = v1921 ^ 771311602u32;
    let mut v1923: u32 = v1922 << 1 as u64;
    let mut v1924: u32 = v1923 & 537924616u32;
    let mut v1925: u32 = v1922.wrapping_add(330067583u32);
    let mut v1926: u32 = v1925.wrapping_sub(v1924);
    let mut v1927: u32 = v1926 & 1646051547u32;
    let mut v1928: u32 = v1927 ^ 1610055547u32;
    let mut v1929: u32 = v1928 << 1 as u64;
    let mut v1930: u32 = v1929 & 69796256u32;
    let mut v1931: u32 = v1930 ^ 238782399u32;
    let mut v1932: u32 = v1928.wrapping_add(452377845u32);
    let mut v1933: u32 = v1932.wrapping_add(v1931);
    let mut v1934: u32 = v1918 & 1073217535u32;
    let mut v1935: u32 = v1934 ^ 114743296u32;
    let mut v1936: u32 = v1935 << 1 as u64;
    let mut v1937: u32 = v1936 & 1718594098u32;
    let mut v1938: u32 = v1935.wrapping_add(4081046809u32);
    let mut v1939: u32 = v1938.wrapping_sub(v1937);
    let mut v1940: u32 = v1939 ^ 2067092921u32;
    let mut v1941: u32 = v1940 << 1 as u64;
    let mut v1942: u32 = v1941 & 191137108u32;
    let mut v1943: u32 = v1940.wrapping_add(95568554u32);
    let mut v1944: u32 = v1943.wrapping_sub(v1942);
    let mut v1945: u32 = v1944 ^ v1933;
    let mut v1946: u32 = v1945 << 2 as u64;
    let mut v1947: u32 = v1946 ^ 1819793532u32;
    let mut v1948: u32 = v1947 << 1 as u64;
    let mut v1949: u32 = v1948 & 3311330488u32;
    let mut v1950: u32 = v1947.wrapping_add(1655665246u32);
    let mut v1951: u32 = v1950.wrapping_sub(v1949);
    let mut v1952: u32 = v1815 << 1 as u64;
    let mut v1953: u32 = v1952 ^ 3323242554u32;
    let mut v1954: u32 = v1953 << 1 as u64;
    let mut v1955: u32 = v1954 & 1799275028u32;
    let mut v1956: u32 = v1953.wrapping_sub(v1955);
    let mut v1957: u32 = v1956.wrapping_add(3047121163u32);
    let mut v1958: u32 = v1815 ^ 1661621277u32;
    let mut v1959: u32 = v1958.wrapping_add(972009251u32);
    let mut v1960: u32 = v1959 ^ 4290355199u32;
    let mut v1961: u32 = v1959 << 1 as u64;
    let mut v1962: u32 = v1961 & 4285743102u32;
    let mut v1963: u32 = v1962.wrapping_add(v1960);
    let mut v1964: u32 = v1957 & 1944018502u32;
    let mut v1965: u32 = v1964 ^ 899363077u32;
    let mut v1966: u32 = v1963.wrapping_add(v1965);
    let mut v1967: u32 = v1957 << 1 as u64;
    let mut v1968: u32 = v1967 & 3887471744u32;
    let mut v1969: u32 = v1968 ^ 2630483967u32;
    let mut v1970: u32 = v1966.wrapping_add(v1969);
    let mut v1971: u32 = v1970 << 1 as u64;
    let mut v1972: u32 = v1971.wrapping_add(4169391606u32);
    let mut v1973: u32 = v1972 & 3895991446u32;
    let mut v1974: u32 = v1827 ^ 502534141u32;
    let mut v1975: u32 = v1837 ^ 1516463557u32;
    let mut v1976: u64 = v1975 as u64;
    let mut v1977: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1974 as u64
    } else {
        (v1974 as u64)
            << (8 as u64 & 31 as u64)
            | v1974 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1978: u32 = v1970.wrapping_add(1885207878u32);
    let mut v1979: u32 = v1978.wrapping_sub(v1973);
    let mut v1980: u64 = v1979 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v923, v1980);
    let mut v1982: u32 = (v1979 as u64 >> 8 as u64)
        as u32;
    let mut v1983: u32 = v1982 & 255u32;
    let mut v1984: u64 = v1983 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v775, v1984);
    let mut v1986: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v1987: u64 = v1986
        .wrapping_add(18446744072458567470 as u64);
    let mut v1988: u64 = v1761 >> 6 as u64;
    let mut v1989: u64 = v1988 & (1020 as u64);
    let mut v1990: u64 = v1989 ^ (184 as u64);
    let mut v1991: u64 = v1987.wrapping_add(v1990);
    let mut v1992: u64 = temari_payload_read_sized::<4>(ctx, v1991);
    let mut v1993: u32 = v1992 as u32;
    let mut v1994: u32 = v1993 ^ 488623530u32;
    let mut v1995: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1994 as u64
    } else {
        (v1994 as u64)
            << (24 as u64 & 31 as u64)
            | v1994 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1996: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    let mut v1997: u64 = v1996 ^ (3854836944 as u64);
    let mut v1998: u64 = v1996 << 1 as u64;
    let mut v1999: u64 = v1998 & (2009579518 as u64);
    let mut v2000: u64 = v1999 ^ (877114974 as u64);
    let mut v2001: u32 = v1918 ^ v1951;
    let mut v2002: u32 = v2001 ^ 2291359737u32;
    let mut v2003: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2002 as u64
    } else {
        (v2002 as u64)
            << (16 as u64 & 31 as u64)
            | v2002 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2004: u64 = v2000.wrapping_add(v1997);
    let mut v2005: u64 = v2004
        .wrapping_add(4294862310 as u64);
    let mut v2006: u64 = v2004
        .wrapping_add(233580155 as u64);
    let mut v2007: u32 = v2004 as u32;
    let mut v2008: u32 = v2007.wrapping_add(3290177537u32);
    let mut v2009: u8 = ((v2008
        < 4061282155 as u64 as u32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v2010: u64 = (if v2009 as i32 != 0 {
        229 as u64
    } else {
        80 as u64
    }) as u64;
    let mut v2011: u64 = if v2009 as i32 != 0 {
        v2005
    } else {
        v2006
    };
    let mut v2012: u64 = v2011 & (4294967295 as u64);
    let mut v2013: u8 = ((v2012
        == (1004684773 as u64)) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v2014: u64 = v2005 & (4294967295 as u64);
    let mut v2015: u64 = if v2013 as i32 != 0 {
        v2010
    } else {
        v2014
    };
    temari_payload_write_sized::<8>(ctx, (*s).v693, v2015);
    let mut v2017: u64 = v1976 << 2 as u64;
    let mut v2018: u64 = v1987.wrapping_add(v2017);
    let mut v2019: u64 = temari_payload_read_sized::<4>(ctx, v2018);
    let mut v2020: u32 = v2019 as u32;
    let mut v2021: u32 = v1995 ^ v1977;
    let mut v2022: u32 = v2021 ^ v2020;
    let mut v2023: u32 = v2022 ^ v2003;
    let mut v2024: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v2025: u64 = v2024
        .wrapping_add(18446744072932022513 as u64);
    let mut v2026: u64 = v1996 >> 22 as u64;
    let mut v2027: u64 = v2026 & (1020 as u64);
    let mut v2028: u64 = v2027 ^ (1000 as u64);
    let mut v2029: u64 = v2025.wrapping_add(v2028);
    let mut v2030: u64 = temari_payload_read_sized::<4>(ctx, v2029);
    let mut v2031: u64 = v2030 & (4294950912 as u64);
    let mut v2032: u64 = v2030 << 32 as u64;
    let mut v2033: u64 = v2032 | v2031;
    let mut v2034: u64 = v2033 >> 14 as u64;
    let mut v2035: u32 = v2034 as u32;
    let mut v2036: u32 = v2035 ^ 3072118376u32;
    let mut v2037: u32 = v2036 << 15 as u64;
    let mut v2038: u32 = v2037 ^ 2677014528u32;
    let mut v2039: u32 = v2038 << 1 as u64;
    let mut v2040: u32 = v2039 & 1498742784u32;
    let mut v2041: u32 = v2038.wrapping_add(749379068u32);
    let mut v2042: u32 = v2041.wrapping_sub(v2040);
    let mut v2043: u32 = (v2036 as u64 >> 17 as u64)
        as u32;
    let mut v2044: u32 = v2043 & 8191u32;
    let mut v2045: u32 = v2044 ^ 7039u32;
    let mut v2046: u32 = v2045 << 1 as u64;
    let mut v2047: u32 = v2046 & 506u32;
    let mut v2048: u32 = v2045.wrapping_add(284827901u32);
    let mut v2049: u32 = v2048.wrapping_sub(v2047);
    let mut v2050: u32 = v2049 ^ 11674109u32;
    let mut v2051: u32 = v2050 << 1 as u64;
    let mut v2052: u32 = v2051 & 1290268u32;
    let mut v2053: u32 = v2050.wrapping_add(1653463054u32);
    let mut v2054: u32 = v2053.wrapping_sub(v2052);
    let mut v2055: u32 = v2042 ^ 749379068u32;
    let mut v2056: u32 = v2054 ^ 1925565568u32;
    let mut v2057: u32 = v2056 | v2055;
    let mut v2058: u32 = v2057 << 1 as u64;
    let mut v2059: u32 = v2058 & 1449604254u32;
    let mut v2060: u32 = v2057.wrapping_add(724802127u32);
    let mut v2061: u32 = v2060.wrapping_sub(v2059);
    let mut v2062: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v2036 as u64
    } else {
        (v2036 as u64)
            << (13 as u64 & 31 as u64)
            | v2036 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2063: u32 = (v2023 as u64 >> 14 as u64)
        as u32;
    let mut v2064: u32 = v2063 & 1020u32;
    let mut v2065: u32 = v2064 ^ 196u32;
    let mut v2066: u64 = v2065 as u64;
    let mut v2067: u64 = v1700.wrapping_add(v2066);
    let mut v2068: u64 = temari_payload_read_sized::<4>(ctx, v2067);
    let mut v2069: u64 = v2068 << 1 as u64;
    let mut v2070: u64 = v2069
        .wrapping_add(3691995686 as u64);
    let mut v2071: u64 = v2070 & (2908511432 as u64);
    let mut v2072: u64 = v2068.wrapping_sub(v2071);
    let mut v2073: u32 = v2072 as u32;
    let mut v2074: u32 = v2073.wrapping_add(1152769911u32);
    let mut v2075: u64 = temari_payload_read_sized::<8>(ctx, (*s).v683);
    let mut v2076: u64 = v2075 >> 22 as u64;
    let mut v2077: u64 = v2076 & (1020 as u64);
    let mut v2078: u64 = v2077 ^ (388 as u64);
    let mut v2079: u64 = v2078.wrapping_add(v2025);
    let mut v2080: u64 = temari_payload_read_sized::<4>(ctx, v2079);
    let mut v2081: u64 = v2080 & (4294950912 as u64);
    let mut v2082: u64 = v2080 << 32 as u64;
    let mut v2083: u64 = v2082 | v2081;
    let mut v2084: u64 = v2083 >> 14 as u64;
    let mut v2085: u32 = v2084 as u32;
    let mut v2086: u32 = v2085 ^ 3072118376u32;
    let mut v2087: u32 = v1996 as u32;
    let mut v2088: u32 = (v2087 as u64 >> 16 as u64)
        as u32;
    let mut v2089: u32 = v2088 & 255u32;
    let mut v2090: u32 = v2089 ^ 102u32;
    let mut v2091: u32 = v2090 << 1 as u64;
    let mut v2092: u32 = v2091 & 132u32;
    let mut v2093: u32 = v2090.wrapping_add(782529346u32);
    let mut v2094: u32 = v2093.wrapping_sub(v2092);
    let mut v2095: u32 = v2094 ^ 227309410u32;
    let mut v2096: u32 = v2095 << 1 as u64;
    let mut v2097: u32 = v2096 & 1174412870u32;
    let mut v2098: u32 = v2095.wrapping_add(1061228323u32);
    let mut v2099: u32 = v2098.wrapping_sub(v2097);
    let mut v2100: u32 = v2099 ^ 476646246u32;
    let mut v2101: u64 = v2100 as u64;
    let mut v2102: u64 = v2101 << 2 as u64;
    let mut v2103: u64 = v2102.wrapping_add(v2025);
    let mut v2104: u64 = temari_payload_read_sized::<4>(ctx, v2103);
    let mut v2105: u32 = (v2087 as u64 >> 8 as u64)
        as u32;
    let mut v2106: u32 = v2105 & 255u32;
    let mut v2107: u64 = temari_payload_read_sized::<8>(ctx, (*s).v775);
    let mut v2108: u64 = v2107 << 2 as u64;
    let mut v2109: u64 = v2108
        & (17179869180 as u64);
    let mut v2110: u64 = v2109 ^ (332 as u64);
    let mut v2111: u64 = v2110.wrapping_add(v1987);
    let mut v2112: u64 = temari_payload_read_sized::<4>(ctx, v2111);
    let mut v2113: u64 = v2075 << 2 as u64;
    let mut v2114: u64 = v2113 & (1020 as u64);
    let mut v2115: u64 = v2114 ^ (216 as u64);
    let mut v2116: u64 = v2115.wrapping_add(v1987);
    let mut v2117: u64 = temari_payload_read_sized::<4>(ctx, v2116);
    let mut v2118: u32 = (v2023 as u64 >> 6 as u64)
        as u32;
    let mut v2119: u32 = v2118 & 1020u32;
    let mut v2120: u32 = v2119 ^ 276u32;
    let mut v2121: u64 = v2120 as u64;
    let mut v2122: u64 = v2025.wrapping_add(v2121);
    let mut v2123: u64 = temari_payload_read_sized::<4>(ctx, v2122);
    let mut v2124: u32 = v2117 as u32;
    let mut v2125: u32 = v2124 ^ 488623530u32;
    let mut v2126: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2125 as u64
    } else {
        (v2125 as u64)
            << (16 as u64 & 31 as u64)
            | v2125 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2127: u32 = v2112 as u32;
    let mut v2128: u32 = v2127 ^ 488623530u32;
    let mut v2129: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2128 as u64
    } else {
        (v2128 as u64)
            << (24 as u64 & 31 as u64)
            | v2128 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2130: u32 = v2062 ^ v2061;
    let mut v2131: u32 = v2130 ^ 383379426u32;
    let mut v2132: u32 = (if 19 as u64
        & 31 as u64 == 0 as u64
    {
        v2131 as u64
    } else {
        (v2131 as u64)
            << (19 as u64 & 31 as u64)
            | v2131 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        19 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2133: u32 = v2132 ^ 231772693u32;
    let mut v2134: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2133 as u64
    } else {
        (v2133 as u64)
            << (8 as u64 & 31 as u64)
            | v2133 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2135: u32 = v2129 ^ v2074;
    let mut v2136: u32 = v2135 ^ v2126;
    let mut v2137: u32 = v2136 ^ v2134;
    let mut v2138: u64 = v2137 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v897, v2138);
    let mut v2140: u64 = temari_payload_read_sized::<8>(ctx, (*s).v849);
    (*s).v2141 = v2140
        .wrapping_add(18446744072981201730 as u64);
    let mut v2142: u32 = v1979 << 2 as u64;
    let mut v2143: u32 = v2142 & 1020u32;
    let mut v2144: u32 = v2143 ^ 1016u32;
    let mut v2145: u64 = v2144 as u64;
    let mut v2146: u64 = (*s).v2141.wrapping_add(v2145);
    let mut v2147: u64 = temari_payload_read_sized::<4>(ctx, v2146);
    let mut v2148: u64 = v2147 & (4294959104 as u64);
    let mut v2149: u64 = v2123 << 32 as u64;
    let mut v2150: u64 = v2123 & (4294950912 as u64);
    let mut v2151: u64 = v2149 | v2150;
    let mut v2152: u64 = v2151 >> 14 as u64;
    let mut v2153: u32 = v2152 as u32;
    let mut v2154: u32 = v2153 ^ 3072118376u32;
    let mut v2155: u32 = v2154 << 2 as u64;
    let mut v2156: u32 = v2154 << 3 as u64;
    let mut v2157: u32 = v2156 & 3357037432u32;
    let mut v2158: u32 = v2155.wrapping_add(1678518717u32);
    let mut v2159: u32 = v2158.wrapping_sub(v2157);
    let mut v2160: u64 = v2104 << 32 as u64;
    let mut v2161: u64 = v2104 & (4294950912 as u64);
    let mut v2162: u64 = v2160 | v2161;
    let mut v2163: u64 = v2162 >> 14 as u64;
    let mut v2164: u32 = v2163 as u32;
    let mut v2165: u32 = v2164 ^ 3072118376u32;
    let mut v2166: u32 = v2165 << 2 as u64;
    let mut v2167: u32 = v2165 << 3 as u64;
    let mut v2168: u32 = v2167 & 3142433640u32;
    let mut v2169: u32 = v2166.wrapping_add(1571216821u32);
    let mut v2170: u32 = v2169.wrapping_sub(v2168);
    let mut v2171: u32 = v2086 << 2 as u64;
    let mut v2172: u32 = v2086 << 3 as u64;
    let mut v2173: u32 = v2172 & 293858104u32;
    let mut v2174: u32 = v2171.wrapping_add(146929052u32);
    let mut v2175: u32 = v2174.wrapping_sub(v2173);
    let mut v2176: u32 = v2175 ^ v2085;
    let mut v2177: u32 = v2176 ^ 686340658u32;
    let mut v2178: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2177 as u64
    } else {
        (v2177 as u64)
            << (8 as u64 & 31 as u64)
            | v2177 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2179: u64 = v2147 << 32 as u64;
    let mut v2180: u64 = v2179 | v2148;
    let mut v2181: u64 = v2180 >> 13 as u64;
    let mut v2182: u32 = v2181 as u32;
    let mut v2183: u32 = v2182 ^ 3141651579u32;
    let mut v2184: u32 = (v2183 as u64 >> 1 as u64)
        as u32;
    let mut v2185: u32 = v2183 & 3007480886u32;
    let mut v2186: u32 = v2184.wrapping_sub(v2185);
    let mut v2187: u32 = v2186.wrapping_add(1503740443u32);
    let mut v2188: u32 = (v2183 as u64 >> 2 as u64)
        as u32;
    let mut v2189: u32 = v2184 & 1421815892u32;
    let mut v2190: u32 = v2106 ^ 91u32;
    let mut v2191: u32 = v2190 << 1 as u64;
    let mut v2192: u32 = v2191 & 278u32;
    let mut v2193: u32 = v2190.wrapping_add(485158027u32);
    let mut v2194: u32 = v2193.wrapping_sub(v2192);
    let mut v2195: u32 = v2194 ^ 82488473u32;
    let mut v2196: u32 = v2195 << 1 as u64;
    let mut v2197: u32 = v2196 & 34756u32;
    let mut v2198: u32 = v2195.wrapping_add(1690852322u32);
    let mut v2199: u32 = v2198.wrapping_sub(v2197);
    let mut v2200: u32 = v2188.wrapping_add(1784649770u32);
    let mut v2201: u32 = v2200.wrapping_sub(v2189);
    let mut v2202: u32 = v2201 ^ v2187;
    let mut v2203: u32 = v2202 ^ v2182;
    let mut v2204: u32 = v2203 ^ 2316240312u32;
    let mut v2205: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2204 as u64
    } else {
        (v2204 as u64)
            << (16 as u64 & 31 as u64)
            | v2204 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2206: u32 = v2159 ^ v2153;
    let mut v2207: u32 = v2206 ^ 1143301651u32;
    let mut v2208: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2207 as u64
    } else {
        (v2207 as u64)
            << (24 as u64 & 31 as u64)
            | v2207 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2209: u32 = v2170 ^ v2178;
    let mut v2210: u32 = v2209 ^ v2208;
    let mut v2211: u32 = v2210 ^ v2205;
    let mut v2212: u32 = v2211 ^ v2165;
    let mut v2213: u64 = v2212 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v775, v2213);
    let mut v2215: u64 = temari_payload_read_sized::<8>(ctx, (*s).v683);
    let mut v2216: u32 = (v1979 as u64 >> 22 as u64)
        as u32;
    let mut v2217: u32 = v2216 & 1020u32;
    let mut v2218: u32 = v2217 ^ 164u32;
    let mut v2219: u64 = v2218 as u64;
    let mut v2220: u64 = v1987.wrapping_add(v2219);
    let mut v2221: u64 = temari_payload_read_sized::<4>(ctx, v2220);
    let mut v2222: u32 = v2221 as u32;
    let mut v2223: u32 = v2222 ^ 488623530u32;
    let mut v2224: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2223 as u64
    } else {
        (v2223 as u64)
            << (8 as u64 & 31 as u64)
            | v2223 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2225: u64 = v2215 >> 14 as u64;
    let mut v2226: u64 = v2225 & (1020 as u64);
    let mut v2227: u64 = v2226 ^ (660 as u64);
    let mut v2228: u64 = v2227.wrapping_add(v1987);
    let mut v2229: u64 = temari_payload_read_sized::<4>(ctx, v2228);
    let mut v2230: u32 = v2229 as u32;
    let mut v2231: u32 = v2224 ^ v2230;
    let mut v2232: u32 = v2199 ^ 2093488909u32;
    let mut v2233: u64 = v2232 as u64;
    let mut v2234: u64 = v2233 << 2 as u64;
    let mut v2235: u64 = v2234.wrapping_add(v1987);
    let mut v2236: u64 = temari_payload_read_sized::<4>(ctx, v2235);
    let mut v2237: u32 = v2236 as u32;
    let mut v2238: u32 = v2237 ^ 488623530u32;
    let mut v2239: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2238 as u64
    } else {
        (v2238 as u64)
            << (24 as u64 & 31 as u64)
            | v2238 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2240: u32 = v2231 ^ 1996078046u32;
    let mut v2241: u32 = v2240 << 1 as u64;
    let mut v2242: u32 = v2241.wrapping_add(2u32);
    let mut v2243: u32 = v2242 & 1332492378u32;
    let mut v2244: u32 = v2240.wrapping_add(666246190u32);
    let mut v2245: u32 = v2244.wrapping_sub(v2243);
    let mut v2246: u32 = v2240 ^ v2239;
    let mut v2247: u32 = v2246.wrapping_add(1u32);
    let mut v2248: u32 = v2247 ^ 998227950u32;
    let mut v2249: u32 = v2248.wrapping_add(v2239);
    let mut v2250: u32 = v2247 << 1 as u64;
    let mut v2251: u32 = v2250 & 1996455900u32;
    let mut v2252: u32 = v2249.wrapping_add(v2251);
    let mut v2253: u32 = v2252 << 1 as u64;
    let mut v2254: u32 = v2253.wrapping_add(151027748u32);
    let mut v2255: u32 = v2254 & 393595402u32;
    let mut v2256: u32 = v2252.wrapping_add(3493537047u32);
    let mut v2257: u32 = v2256.wrapping_sub(v2255);
    let mut v2258: u32 = v2245 ^ v2257;
    let mut v2259: u32 = v2258 ^ v2231;
    let mut v2260: u32 = v2259 ^ 2768944393u32;
    let mut v2261: u32 = v2260.wrapping_add(v2239);
    let mut v2262: u32 = v2261 << 1 as u64;
    let mut v2263: u32 = v2262 & 3117964412u32;
    let mut v2264: u32 = v2023 << 2 as u64;
    let mut v2265: u32 = v2264 & 1020u32;
    let mut v2266: u64 = v2265 as u64;
    let mut v2267: u64 = v2025.wrapping_add(v2266);
    let mut v2268: u64 = temari_payload_read_sized::<4>(ctx, v2267);
    let mut v2269: u32 = (v2023 as u64 >> 22 as u64)
        as u32;
    let mut v2270: u32 = v2269 & 1020u32;
    let mut v2271: u32 = v2270 ^ 148u32;
    let mut v2272: u64 = v2271 as u64;
    let mut v2273: u64 = (*s).v2141.wrapping_add(v2272);
    let mut v2274: u64 = temari_payload_read_sized::<4>(ctx, v2273);
    let mut v2275: u64 = v2274 & (4294959104 as u64);
    let mut v2276: u64 = v2268 << 32 as u64;
    let mut v2277: u64 = v2268 & (4294950912 as u64);
    let mut v2278: u64 = v2276 | v2277;
    let mut v2279: u64 = v2278 >> 14 as u64;
    let mut v2280: u32 = v2279 as u32;
    let mut v2281: u32 = v2280 ^ 3072118376u32;
    let mut v2282: u32 = v2281 << 2 as u64;
    let mut v2283: u32 = v2281 << 3 as u64;
    let mut v2284: u32 = v2283 & 1851651776u32;
    let mut v2285: u32 = v2282.wrapping_sub(v2284);
    let mut v2286: u32 = v2285.wrapping_add(925825888u32);
    let mut v2287: u32 = v2286 & 1139662232u32;
    let mut v2288: u32 = v2287 ^ 2741504u32;
    let mut v2289: u32 = v2288 << 1 as u64;
    let mut v2290: u32 = v2289 & 2198057232u32;
    let mut v2291: u32 = v2288.wrapping_add(1838283434u32);
    let mut v2292: u32 = v2291.wrapping_sub(v2290);
    let mut v2293: u32 = v2292 ^ 756148842u32;
    let mut v2294: u32 = v2293 << 1 as u64;
    let mut v2295: u32 = v2294 & 405819888u32;
    let mut v2296: u32 = v2293.wrapping_add(202909945u32);
    let mut v2297: u32 = v2296.wrapping_sub(v2295);
    let mut v2298: u32 = v2280 ^ 1419806875u32;
    let mut v2299: u32 = v2298 & 4249281173u32;
    let mut v2300: u32 = v2298 & 3198893836u32;
    let mut v2301: u32 = v2298 << 1 as u64;
    let mut v2302: u32 = v2301 & 1413888536u32;
    let mut v2303: u32 = v2300.wrapping_add(2854739292u32);
    let mut v2304: u32 = v2303.wrapping_sub(v2302);
    let mut v2305: u32 = v2299 ^ v2304;
    let mut v2306: u32 = v2305 ^ 143645532u32;
    let mut v2307: u32 = v2306 << 1 as u64;
    let mut v2308: u32 = v2307 & 3667446706u32;
    let mut v2309: u32 = v2306.wrapping_add(3981207001u32);
    let mut v2310: u32 = v2309.wrapping_sub(v2308);
    let mut v2311: u32 = v2310 ^ v2297;
    let mut v2312: u32 = v2311 ^ 5885937u32;
    let mut v2313: u32 = v2286 & 3155305060u32;
    let mut v2314: u32 = v2313 ^ 2618303012u32;
    let mut v2315: u32 = v2314 << 1 as u64;
    let mut v2316: u32 = v2315 & 1612711048u32;
    let mut v2317: u32 = v2314.wrapping_add(1924406230u32);
    let mut v2318: u32 = v2317.wrapping_sub(v2316);
    let mut v2319: u32 = v2318 ^ 841759642u32;
    let mut v2320: u32 = v2319 << 1 as u64;
    let mut v2321: u32 = v2320 & 2285903504u32;
    let mut v2322: u32 = v2319.wrapping_add(3324337995u32);
    let mut v2323: u32 = v2322.wrapping_sub(v2321);
    let mut v2324: u32 = v2280 ^ 4017836073u32;
    let mut v2325: u32 = v2324 & 1216049507u32;
    let mut v2326: u32 = v2324 & 4100543237u32;
    let mut v2327: u32 = v2324 << 1 as u64;
    let mut v2328: u32 = v2327 & 3901891584u32;
    let mut v2329: u32 = v2326.wrapping_add(2009699874u32);
    let mut v2330: u32 = v2329.wrapping_sub(v2328);
    let mut v2331: u32 = v2325 ^ v2330;
    let mut v2332: u32 = v2331 ^ 665355299u32;
    let mut v2333: u32 = v2332 << 1 as u64;
    let mut v2334: u32 = v2333 & 1893760066u32;
    let mut v2335: u32 = v2332.wrapping_add(946880049u32);
    let mut v2336: u32 = v2335.wrapping_sub(v2334);
    let mut v2337: u32 = v2336 ^ v2323;
    let mut v2338: u32 = v2337 ^ 1790734643u32;
    let mut v2339: u32 = v2312 | v2338;
    let mut v2340: u64 = v2274 << 32 as u64;
    let mut v2341: u64 = v2340 | v2275;
    let mut v2342: u64 = v2341 >> 13 as u64;
    let mut v2343: u32 = v2342 as u32;
    let mut v2344: u32 = v2343 ^ 3141651579u32;
    let mut v2345: u64 = temari_payload_read_sized::<8>(ctx, (*s).v683);
    let mut v2346: u32 = v2339 << 1 as u64;
    let mut v2347: u32 = v2346 & 729439724u32;
    let mut v2348: u32 = v2339.wrapping_add(364719862u32);
    let mut v2349: u32 = v2348.wrapping_sub(v2347);
    let mut v2350: u32 = (v2344 as u64 >> 1 as u64)
        as u32;
    let mut v2351: u32 = v2344 & 2663145186u32;
    let mut v2352: u32 = v2350.wrapping_sub(v2351);
    let mut v2353: u32 = v2352.wrapping_add(1331572593u32);
    let mut v2354: u32 = (v2344 as u64 >> 2 as u64)
        as u32;
    let mut v2355: u32 = v2350 & 361880698u32;
    let mut v2356: u32 = v2349 ^ 4110701488u32;
    let mut v2357: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2356 as u64
    } else {
        (v2356 as u64)
            << (16 as u64 & 31 as u64)
            | v2356 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2358: u32 = v2261.wrapping_add(1558982206u32);
    let mut v2359: u32 = v2358.wrapping_sub(v2263);
    let mut v2360: u32 = v2357 ^ v2359;
    let mut v2361: u32 = v2354.wrapping_add(180940349u32);
    let mut v2362: u32 = v2361.wrapping_sub(v2355);
    let mut v2363: u64 = temari_payload_read_sized::<4>(ctx, (*s).v923);
    let mut v2364: u64 = v2363 >> 14 as u64;
    let mut v2365: u64 = v2364 & (1020 as u64);
    let mut v2366: u64 = v2365 ^ (224 as u64);
    let mut v2367: u64 = v2366.wrapping_add(v2025);
    let mut v2368: u64 = temari_payload_read_sized::<4>(ctx, v2367);
    let mut v2369: u64 = v2368 & (4294950912 as u64);
    let mut v2370: u64 = v2368 << 32 as u64;
    let mut v2371: u64 = v2370 | v2369;
    let mut v2372: u64 = v2371 >> 14 as u64;
    let mut v2373: u32 = v2372 as u32;
    let mut v2374: u32 = v2373 ^ 3072118376u32;
    let mut v2375: u32 = v2374 << 3 as u64;
    let mut v2376: u32 = v2375 & 2642050312u32;
    let mut v2377: u32 = v2374 << 2 as u64;
    let mut v2378: u64 = v2345 >> 6 as u64;
    let mut v2379: u64 = v2378 & (1020 as u64);
    let mut v2380: u64 = v2379 ^ (676 as u64);
    let mut v2381: u64 = v2380.wrapping_add(v2025);
    let mut v2382: u64 = temari_payload_read_sized::<4>(ctx, v2381);
    let mut v2383: u32 = (v2360 as u64 >> 16 as u64)
        as u32;
    let mut v2384: u32 = v2383 & 255u32;
    let mut v2385: u32 = v2384 ^ 9u32;
    let mut v2386: u32 = v2360 & 255u32;
    let mut v2387: u64 = v2386 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v923, v2387);
    let mut v2389: u32 = (v2360 as u64 >> 15 as u64)
        as u32;
    let mut v2390: u32 = v2389 & 172u32;
    let mut v2391: u64 = temari_payload_read_sized::<8>(ctx, (*s).v693);
    let mut v2392: u64 = v2391
        .wrapping_add(27 as u64);
    let mut v2393: u64 = v2392 & (255 as u64);
    let mut v2394: u64 = v2391 << 1 as u64;
    let mut v2395: u64 = v2394
        .wrapping_add(54 as u64);
    let mut v2396: u64 = v2395 & (388 as u64);
    let mut v2397: u64 = v2393.wrapping_sub(v2396);
    let mut v2398: u64 = v2397 << 2 as u64;
    let mut v2399: u64 = v2398
        .wrapping_add(2439742216 as u64);
    let mut v2400: u64 = v2399
        & (17179869180 as u64);
    let mut v2401: u64 = v2400 ^ (2439741916 as u64);
    let mut v2402: u64 = v2401.wrapping_add((*s).v2141);
    let mut v2403: u64 = temari_payload_read_sized::<4>(ctx, v2402);
    let mut v2404: u64 = v2403 & (4294959104 as u64);
    let mut v2405: u64 = v2382 << 32 as u64;
    let mut v2406: u64 = v2382 & (4294950912 as u64);
    let mut v2407: u64 = v2405 | v2406;
    let mut v2408: u64 = v2407 >> 14 as u64;
    let mut v2409: u32 = v2408 as u32;
    let mut v2410: u32 = v2409 ^ 3072118376u32;
    let mut v2411: u32 = v2410 << 2 as u64;
    let mut v2412: u32 = v2410 << 3 as u64;
    let mut v2413: u32 = v2412 & 1940134656u32;
    let mut v2414: u32 = v2411.wrapping_add(970067328u32);
    let mut v2415: u32 = v2414.wrapping_sub(v2413);
    let mut v2416: u32 = (v2360 as u64 >> 8 as u64)
        as u32;
    let mut v2417: u32 = v2416 & 255u32;
    let mut v2418: u64 = v2403 << 32 as u64;
    let mut v2419: u64 = v2418 | v2404;
    let mut v2420: u64 = v2419 >> 13 as u64;
    let mut v2421: u32 = v2420 as u32;
    let mut v2422: u32 = v2421 ^ 3141651579u32;
    let mut v2423: u32 = (v2422 as u64 >> 1 as u64)
        as u32;
    let mut v2424: u32 = v2422 & 3331016042u32;
    let mut v2425: u32 = v2423.wrapping_sub(v2424);
    let mut v2426: u32 = v2425.wrapping_add(1665508021u32);
    let mut v2427: u32 = (v2422 as u64 >> 2 as u64)
        as u32;
    let mut v2428: u32 = v2423 & 294584632u32;
    let mut v2429: u32 = v2415 ^ v2409;
    let mut v2430: u32 = v2429 ^ 435896878u32;
    let mut v2431: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2430 as u64
    } else {
        (v2430 as u64)
            << (24 as u64 & 31 as u64)
            | v2430 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2432: u32 = v2427.wrapping_add(147292316u32);
    let mut v2433: u32 = v2432.wrapping_sub(v2428);
    let mut v2434: u32 = v2377.wrapping_add(1321025159u32);
    let mut v2435: u32 = v2434.wrapping_sub(v2376);
    let mut v2436: u32 = v2433 ^ v2426;
    let mut v2437: u32 = v2436 ^ v2421;
    let mut v2438: u32 = v2437 ^ 3530816928u32;
    let mut v2439: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2438 as u64
    } else {
        (v2438 as u64)
            << (16 as u64 & 31 as u64)
            | v2438 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2440: u32 = v2362 ^ v2353;
    let mut v2441: u32 = v2440 ^ v2343;
    let mut v2442: u32 = v2441 ^ 4234616517u32;
    let mut v2443: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2442 as u64
    } else {
        (v2442 as u64)
            << (8 as u64 & 31 as u64)
            | v2442 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2444: u32 = v2435 ^ v2443;
    let mut v2445: u32 = v2444 ^ v2431;
    let mut v2446: u32 = v2445 ^ v2439;
    let mut v2447: u32 = v2446 ^ v2374;
    let mut v2448: u32 = v2417 ^ 65u32;
    let mut v2449: u32 = (v2360 as u64 >> 7 as u64)
        as u32;
    let mut v2450: u32 = v2449 & 56u32;
    let mut v2451: u32 = v2448.wrapping_sub(v2450);
    let mut v2452: u32 = v2451.wrapping_add(1031759900u32);
    let mut v2453: u32 = v2452 ^ 477628531u32;
    let mut v2454: u32 = v2453 << 1 as u64;
    let mut v2455: u32 = v2454 & 1074693586u32;
    let mut v2456: u32 = v2453.wrapping_add(717210345u32);
    let mut v2457: u32 = v2456.wrapping_sub(v2455);
    let mut v2458: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v2459: u64 = v2458
        .wrapping_add(18446744072930769706 as u64);
    let mut v2460: u32 = (v2447 as u64 >> 14 as u64)
        as u32;
    let mut v2461: u32 = v2460 & 1020u32;
    let mut v2462: u32 = v2461 ^ 572u32;
    let mut v2463: u64 = v2462 as u64;
    let mut v2464: u64 = v2459.wrapping_add(v2463);
    let mut v2465: u64 = temari_payload_read_sized::<4>(ctx, v2464);
    let mut v2466: u64 = temari_payload_read_sized::<4>(ctx, (*s).v897);
    let mut v2467: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v2468: u64 = v2467
        .wrapping_add(18446744072458567470 as u64);
    let mut v2469: u64 = v2466 >> 22 as u64;
    let mut v2470: u64 = v2469 & (1020 as u64);
    let mut v2471: u64 = v2470 ^ (140 as u64);
    let mut v2472: u64 = v2471.wrapping_add(v2468);
    let mut v2473: u64 = temari_payload_read_sized::<4>(ctx, v2472);
    let mut v2474: u32 = v2457 ^ 196649659u32;
    let mut v2475: u64 = v2474 as u64;
    let mut v2476: u64 = v2475 << 2 as u64;
    let mut v2477: u64 = v2476.wrapping_add(v2459);
    let mut v2478: u64 = temari_payload_read_sized::<4>(ctx, v2477);
    let mut v2479: u64 = v2478 << 1 as u64;
    let mut v2480: u64 = v2479
        .wrapping_add(470770214 as u64);
    let mut v2481: u64 = v2480 & (652521340 as u64);
    let mut v2482: u64 = v2478.wrapping_sub(v2481);
    let mut v2483: u32 = v2482 as u32;
    let mut v2484: u32 = v2483.wrapping_add(24774865u32);
    let mut v2485: u64 = temari_payload_read_sized::<4>(ctx, (*s).v775);
    let mut v2486: u64 = v2485 << 2 as u64;
    let mut v2487: u64 = v2486 & (1020 as u64);
    let mut v2488: u64 = v2487 ^ (448 as u64);
    let mut v2489: u64 = v2488.wrapping_add((*s).v2141);
    let mut v2490: u64 = temari_payload_read_sized::<4>(ctx, v2489);
    let mut v2491: u64 = v2490 & (4294959104 as u64);
    let mut v2492: u64 = v2465 << 1 as u64;
    let mut v2493: u64 = v2492
        .wrapping_add(470770214 as u64);
    let mut v2494: u64 = v2493 & (832008142 as u64);
    let mut v2495: u64 = v2465.wrapping_sub(v2494);
    let mut v2496: u32 = v2495 as u32;
    let mut v2497: u32 = v2496.wrapping_add(114518266u32);
    let mut v2498: u32 = v2473 as u32;
    let mut v2499: u32 = v2498 ^ 488623530u32;
    let mut v2500: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2499 as u64
    } else {
        (v2499 as u64)
            << (8 as u64 & 31 as u64)
            | v2499 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2501: u32 = v2497 ^ v2500;
    let mut v2502: u64 = v2490 << 32 as u64;
    let mut v2503: u64 = v2502 | v2491;
    let mut v2504: u64 = v2503 >> 13 as u64;
    let mut v2505: u32 = v2504 as u32;
    let mut v2506: u32 = v2505 ^ 3141651579u32;
    let mut v2507: u64 = v2485 >> 8 as u64;
    let mut v2508: u64 = v2507 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v683, v2508);
    let mut v2510: u32 = (v2506 as u64 >> 1 as u64)
        as u32;
    let mut v2511: u32 = v2506 & 2265446648u32;
    let mut v2512: u32 = v2510.wrapping_sub(v2511);
    let mut v2513: u32 = v2512.wrapping_add(1132723324u32);
    let mut v2514: u32 = (v2506 as u64 >> 2 as u64)
        as u32;
    let mut v2515: u32 = v2510 & 382572788u32;
    let mut v2516: u32 = v2514.wrapping_add(1265028218u32);
    let mut v2517: u32 = v2516.wrapping_sub(v2515);
    let mut v2518: u32 = v2517 ^ v2513;
    let mut v2519: u32 = v2518 ^ v2505;
    let mut v2520: u32 = v2519 ^ 2970939279u32;
    let mut v2521: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2520 as u64
    } else {
        (v2520 as u64)
            << (16 as u64 & 31 as u64)
            | v2520 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2522: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v2523: u64 = v2522
        .wrapping_add(18446744072932022513 as u64);
    let mut v2524: u64 = v2485 >> 22 as u64;
    let mut v2525: u64 = v2524 & (1020 as u64);
    let mut v2526: u64 = v2525 ^ (748 as u64);
    let mut v2527: u64 = v2523.wrapping_add(v2526);
    let mut v2528: u64 = temari_payload_read_sized::<4>(ctx, v2527);
    let mut v2529: u64 = v2528 & (4294950912 as u64);
    let mut v2530: u64 = v2528 << 32 as u64;
    let mut v2531: u64 = v2530 | v2529;
    let mut v2532: u64 = v2531 >> 14 as u64;
    let mut v2533: u32 = v2532 as u32;
    let mut v2534: u32 = v2533 ^ 3072118376u32;
    let mut v2535: u32 = v2534 << 3 as u64;
    let mut v2536: u32 = v2535 & 3072569352u32;
    let mut v2537: u32 = v2534 << 2 as u64;
    let mut v2538: u64 = v2466 >> 14 as u64;
    let mut v2539: u64 = v2538 & (1020 as u64);
    let mut v2540: u64 = v2539 ^ (184 as u64);
    let mut v2541: u64 = v2540.wrapping_add((*s).v2141);
    let mut v2542: u64 = temari_payload_read_sized::<4>(ctx, v2541);
    let mut v2543: u64 = v2542 & (4294959104 as u64);
    let mut v2544: u64 = v2542 << 32 as u64;
    let mut v2545: u64 = v2544 | v2543;
    let mut v2546: u64 = v2545 >> 13 as u64;
    let mut v2547: u32 = v2546 as u32;
    let mut v2548: u32 = v2547 ^ 3141651579u32;
    let mut v2549: u32 = (v2360 as u64 >> 22 as u64)
        as u32;
    let mut v2550: u32 = v2549 & 1020u32;
    let mut v2551: u32 = v2550 ^ 712u32;
    let mut v2552: u64 = v2551 as u64;
    let mut v2553: u64 = (*s).v2141.wrapping_add(v2552);
    let mut v2554: u64 = temari_payload_read_sized::<4>(ctx, v2553);
    let mut v2555: u32 = v2537.wrapping_add(1536284676u32);
    let mut v2556: u32 = v2555.wrapping_sub(v2536);
    let mut v2557: u32 = v2484 ^ 1644816994u32;
    let mut v2558: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2557 as u64
    } else {
        (v2557 as u64)
            << (24 as u64 & 31 as u64)
            | v2557 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2559: u32 = v2501 ^ v2558;
    let mut v2560: u32 = v2559 ^ v2521;
    let mut v2561: u64 = v2560 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v775, v2561);
    let mut v2563: u64 = v2485 >> 14 as u64;
    let mut v2564: u64 = v2563 & (1020 as u64);
    let mut v2565: u64 = v2564 ^ (636 as u64);
    let mut v2566: u64 = v2565.wrapping_add((*s).v2141);
    let mut v2567: u64 = temari_payload_read_sized::<4>(ctx, v2566);
    let mut v2568: u64 = v2567 & (4294959104 as u64);
    let mut v2569: u64 = v2554 << 32 as u64;
    let mut v2570: u64 = v2554 & (4294959104 as u64);
    let mut v2571: u64 = v2569 | v2570;
    let mut v2572: u64 = v2571 >> 13 as u64;
    let mut v2573: u32 = v2572 as u32;
    let mut v2574: u32 = v2573 ^ 3141651579u32;
    let mut v2575: u32 = (v2574 as u64 >> 2 as u64)
        as u32;
    let mut v2576: u32 = (v2574 as u64 >> 1 as u64)
        as u32;
    let mut v2577: u32 = v2576 & 1127449260u32;
    let mut v2578: u32 = v2575.wrapping_add(563724630u32);
    let mut v2579: u32 = v2578.wrapping_sub(v2577);
    let mut v2580: u32 = v2574 & 624551438u32;
    let mut v2581: u32 = v2576.wrapping_sub(v2580);
    let mut v2582: u32 = v2581.wrapping_add(312275719u32);
    let mut v2583: u64 = v2567 << 32 as u64;
    let mut v2584: u64 = v2583 | v2568;
    let mut v2585: u64 = v2584 >> 13 as u64;
    let mut v2586: u32 = v2585 as u32;
    let mut v2587: u32 = v2586 ^ 3141651579u32;
    let mut v2588: u64 = v2466 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v928, v2588);
    let mut v2590: u32 = v2447 << 2 as u64;
    let mut v2591: u32 = v2590 & 1020u32;
    let mut v2592: u32 = v2591 ^ 244u32;
    let mut v2593: u64 = v2592 as u64;
    let mut v2594: u64 = v2468.wrapping_add(v2593);
    let mut v2595: u64 = temari_payload_read_sized::<4>(ctx, v2594);
    let mut v2596: u32 = v2595 as u32;
    let mut v2597: u32 = v2596 ^ 488623530u32;
    let mut v2598: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2597 as u64
    } else {
        (v2597 as u64)
            << (16 as u64 & 31 as u64)
            | v2597 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2599: u32 = (v2587 as u64 >> 2 as u64)
        as u32;
    let mut v2600: u32 = (v2587 as u64 >> 1 as u64)
        as u32;
    let mut v2601: u32 = v2587 & 4115753452u32;
    let mut v2602: u32 = v2600.wrapping_sub(v2601);
    let mut v2603: u32 = v2602.wrapping_add(2057876726u32);
    let mut v2604: u32 = v2600 & 628057576u32;
    let mut v2605: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v2606: u64 = v2466 >> 6 as u64;
    let mut v2607: u64 = v2606 & (1020 as u64);
    let mut v2608: u64 = v2607 ^ (152 as u64);
    let mut v2609: u64 = v2608
        .wrapping_add(18446744072930769706 as u64);
    let mut v2610: u64 = v2609.wrapping_add(v2605);
    let mut v2611: u64 = temari_payload_read_sized::<4>(ctx, v2610);
    let mut v2612: u32 = v2611 as u32;
    let mut v2613: u32 = v2612 << 1 as u64;
    let mut v2614: u32 = v2613.wrapping_add(3691995686u32);
    let mut v2615: u32 = v2614 & 2417124078u32;
    let mut v2616: u32 = v2612.wrapping_add(907076234u32);
    let mut v2617: u32 = v2616.wrapping_sub(v2615);
    let mut v2618: u32 = v2599.wrapping_add(314028788u32);
    let mut v2619: u32 = v2618.wrapping_sub(v2604);
    let mut v2620: u32 = v2617 ^ 963808427u32;
    let mut v2621: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2620 as u64
    } else {
        (v2620 as u64)
            << (24 as u64 & 31 as u64)
            | v2620 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2622: u32 = v2579 ^ v2582;
    let mut v2623: u32 = v2622 ^ v2573;
    let mut v2624: u32 = v2623 ^ 2331307480u32;
    let mut v2625: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2624 as u64
    } else {
        (v2624 as u64)
            << (8 as u64 & 31 as u64)
            | v2624 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2626: u32 = v2598 ^ v2603;
    let mut v2627: u32 = v2626 ^ v2619;
    let mut v2628: u32 = v2627 ^ v2625;
    let mut v2629: u32 = v2628 ^ v2621;
    let mut v2630: u32 = v2629 ^ v2587;
    let mut v2631: u64 = v2630 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v693, v2631);
    let mut v2633: u32 = v2630 << 2 as u64;
    let mut v2634: u32 = v2633 & 1020u32;
    let mut v2635: u32 = v2634 ^ 456u32;
    let mut v2636: u64 = v2635 as u64;
    let mut v2637: u64 = (*s).v2141.wrapping_add(v2636);
    let mut v2638: u64 = temari_payload_read_sized::<4>(ctx, v2637);
    let mut v2639: u64 = v2638 & (4294967295 as u64);
    let mut v2640: u64 = v2638 & (13 as u64);
    let mut v2641: u64 = v2640 ^ (5 as u64);
    let mut v2642: u64 = v2641 << 1 as u64;
    let mut v2643: u64 = v2642 & (24 as u64);
    let mut v2644: u64 = v2641.wrapping_sub(v2643);
    let mut v2645: u32 = v2644 as u32;
    let mut v2646: u32 = v2645.wrapping_add(400269820u32);
    let mut v2647: u32 = v2646 ^ 133914873u32;
    let mut v2648: u32 = v2647 << 1 as u64;
    let mut v2649: u32 = v2648 & 234u32;
    let mut v2650: u32 = v2647.wrapping_sub(v2649);
    let mut v2651: u32 = (v2548 as u64 >> 1 as u64)
        as u32;
    let mut v2652: u32 = v2548 & 2087225286u32;
    temari_payload_write_sized::<8>(ctx, (*s).v897, v2639);
    let mut v2654: u64 = v2639 ^ (965703528 as u64);
    let mut v2655: u32 = v2650 & 4294967040u32;
    let mut v2656: u32 = v2650.wrapping_add(245u32);
    let mut v2657: u32 = v2656 & 255u32;
    let mut v2658: u32 = v2657 | v2655;
    let mut v2659: u64 = v2658 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v687, v2659);
    let mut v2661: u32 = v2656 & 31u32;
    let mut v2662: u32 = v2661 ^ 29u32;
    let mut v2663: u64 = v2662 as u64;
    (*s).v2664 = v2654 >> v2663;
    let mut v2665: u32 = v2651.wrapping_sub(v2652);
    let mut v2666: u32 = v2665.wrapping_add(1043612643u32);
    let mut v2667: u32 = (v2548 as u64 >> 2 as u64)
        as u32;
    let mut v2668: u32 = v2651 & 1452488250u32;
    let mut v2669: u32 = (v2447 as u64 >> 6 as u64)
        as u32;
    let mut v2670: u32 = v2669 & 1020u32;
    let mut v2671: u32 = v2670 ^ 848u32;
    let mut v2672: u64 = v2671 as u64;
    let mut v2673: u64 = (*s).v2141.wrapping_add(v2672);
    let mut v2674: u64 = temari_payload_read_sized::<4>(ctx, v2673);
    let mut v2675: u64 = temari_payload_read_sized::<8>(ctx, (*s).v923);
    let mut v2676: u32 = v2675 as u32;
    let mut v2677: u32 = v2676 ^ 47u32;
    let mut v2678: u32 = v2677 << 1 as u64;
    let mut v2679: u32 = v2678 & 276u32;
    let mut v2680: u32 = v2677.wrapping_add(834380938u32);
    let mut v2681: u32 = v2680.wrapping_sub(v2679);
    let mut v2682: u32 = v2681 ^ 274443403u32;
    let mut v2683: u32 = v2682 << 1 as u64;
    let mut v2684: u32 = v2683 & 37751166u32;
    let mut v2685: u32 = v2682.wrapping_add(322569407u32);
    let mut v2686: u32 = v2685.wrapping_sub(v2684);
    let mut v2687: u32 = v2686 ^ 853150773u32;
    let mut v2688: u64 = v2687 as u64;
    let mut v2689: u64 = v2688 << 2 as u64;
    let mut v2690: u64 = v2689.wrapping_add((*s).v2141);
    let mut v2691: u64 = temari_payload_read_sized::<4>(ctx, v2690);
    let mut v2692: u64 = v2691 & (4294959104 as u64);
    let mut v2693: u64 = v2674 << 32 as u64;
    let mut v2694: u64 = v2674 & (4294959104 as u64);
    let mut v2695: u64 = v2693 | v2694;
    let mut v2696: u64 = v2695 >> 13 as u64;
    let mut v2697: u32 = v2696 as u32;
    let mut v2698: u32 = v2697 ^ 3141651579u32;
    let mut v2699: u32 = (v2698 as u64 >> 2 as u64)
        as u32;
    let mut v2700: u32 = (v2698 as u64 >> 1 as u64)
        as u32;
    let mut v2701: u32 = v2700 & 1138337312u32;
    let mut v2702: u32 = v2699.wrapping_add(1642910480u32);
    let mut v2703: u32 = v2702.wrapping_sub(v2701);
    let mut v2704: u32 = v2698 & 2092068650u32;
    let mut v2705: u32 = v2700.wrapping_sub(v2704);
    let mut v2706: u32 = v2705.wrapping_add(1046034325u32);
    let mut v2707: u64 = v2691 << 32 as u64;
    let mut v2708: u64 = v2707 | v2692;
    let mut v2709: u64 = v2708 >> 13 as u64;
    let mut v2710: u32 = v2709 as u32;
    let mut v2711: u32 = v2710 ^ 3141651579u32;
    let mut v2712: u32 = (v2711 as u64 >> 1 as u64)
        as u32;
    let mut v2713: u32 = v2711 & 3480018636u32;
    let mut v2714: u32 = v2712.wrapping_sub(v2713);
    let mut v2715: u32 = v2714.wrapping_add(1740009318u32);
    let mut v2716: u32 = (v2711 as u64 >> 2 as u64)
        as u32;
    let mut v2717: u32 = v2712 & 1512838234u32;
    let mut v2718: u32 = v2716.wrapping_add(1830160941u32);
    let mut v2719: u32 = v2718.wrapping_sub(v2717);
    let mut v2720: u32 = v2667.wrapping_add(1799985949u32);
    let mut v2721: u32 = v2720.wrapping_sub(v2668);
    let mut v2722: u32 = v2556 ^ v2533;
    let mut v2723: u32 = v2722 ^ 2075695018u32;
    let mut v2724: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2723 as u64
    } else {
        (v2723 as u64)
            << (8 as u64 & 31 as u64)
            | v2723 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2725: u32 = v2703 ^ v2706;
    let mut v2726: u32 = v2725 ^ v2697;
    let mut v2727: u32 = v2726 ^ 3863231244u32;
    let mut v2728: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2727 as u64
    } else {
        (v2727 as u64)
            << (24 as u64 & 31 as u64)
            | v2727 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2729: u32 = v2719 ^ v2715;
    let mut v2730: u32 = v2729 ^ v2710;
    let mut v2731: u32 = v2730 ^ 3008477890u32;
    let mut v2732: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2731 as u64
    } else {
        (v2731 as u64)
            << (16 as u64 & 31 as u64)
            | v2731 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2733: u32 = v2721 ^ v2666;
    let mut v2734: u32 = v2733 ^ v2724;
    let mut v2735: u32 = v2734 ^ v2728;
    let mut v2736: u32 = v2735 ^ v2732;
    (*s).v2737 = v2736 ^ v2548;
    let mut v2738: u32 = v2385.wrapping_sub(v2390);
    let mut v2739: u32 = v2738.wrapping_add(3330646u32);
    let mut v2740: u32 = v2739 ^ 1235510u32;
    let mut v2741: u32 = v2740 << 1 as u64;
    let mut v2742: u32 = v2741 & 4199794u32;
    let mut v2743: u32 = v2740.wrapping_add(220629689u32);
    let mut v2744: u32 = v2743.wrapping_sub(v2742);
    let mut v2745: u32 = v2744 ^ 218530449u32;
    let mut v2746: u64 = v2745 as u64;
    let mut v2747: u64 = temari_payload_read_sized::<4>(ctx, (*s).v775);
    let mut v2748: u64 = v2747 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v923, v2748);
    let mut v2750: u64 = v2747 >> 8 as u64;
    let mut v2751: u64 = v2750 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v900, v2751);
    let mut v2753: u64 = v2747 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v761, v2753);
    let mut v2755: u64 = v2746 << 2 as u64;
    let mut v2756: u64 = v2755.wrapping_add((*s).v2141);
    let mut v2757: u64 = temari_payload_read_sized::<4>(ctx, v2756);
    let mut v2758: u64 = temari_payload_read_sized::<8>(ctx, (*s).v683);
    let mut v2759: u64 = temari_payload_read_sized::<8>(ctx, (*s).v38);
    let mut v2760: u64 = v2759
        .wrapping_add(18446744072930769706 as u64);
    let mut v2761: u64 = v2758 << 2 as u64;
    let mut v2762: u64 = v2761
        & (17179869180 as u64);
    let mut v2763: u64 = v2762 ^ (880 as u64);
    let mut v2764: u64 = v2763.wrapping_add(v2760);
    let mut v2765: u64 = temari_payload_read_sized::<4>(ctx, v2764);
    let mut v2766: u64 = temari_payload_read_sized::<8>(ctx, (*s).v928);
    let mut v2767: u64 = temari_payload_read_sized::<8>(ctx, (*s).v27);
    let mut v2768: u64 = v2767
        .wrapping_add(18446744072932022513 as u64);
    let mut v2769: u64 = v2766 << 2 as u64;
    let mut v2770: u64 = v2769
        & (17179869180 as u64);
    let mut v2771: u64 = v2770 ^ (984 as u64);
    let mut v2772: u64 = v2768.wrapping_add(v2771);
    let mut v2773: u64 = temari_payload_read_sized::<4>(ctx, v2772);
    let mut v2774: u64 = v2773 & (4294950912 as u64);
    let mut v2775: u64 = v2765 << 1 as u64;
    let mut v2776: u64 = v2775
        .wrapping_add(202334758 as u64);
    let mut v2777: u64 = v2776 & (155338646 as u64);
    let mut v2778: u64 = v2765.wrapping_sub(v2777);
    let mut v2779: u32 = v2778 as u32;
    let mut v2780: u32 = v2779.wrapping_add(4071150814u32);
    let mut v2781: u64 = v2757 << 32 as u64;
    let mut v2782: u64 = v2757 & (4294959104 as u64);
    let mut v2783: u64 = v2781 | v2782;
    let mut v2784: u64 = v2783 >> 13 as u64;
    let mut v2785: u32 = v2784 as u32;
    let mut v2786: u32 = v2785 ^ 3141651579u32;
    let mut v2787: u64 = v2773 << 32 as u64;
    let mut v2788: u64 = v2787 | v2774;
    let mut v2789: u64 = v2788 >> 14 as u64;
    let mut v2790: u32 = v2789 as u32;
    let mut v2791: u32 = v2790 ^ 3072118376u32;
    let mut v2792: u32 = v2791 << 3 as u64;
    let mut v2793: u32 = v2792 & 2452129600u32;
    let mut v2794: u32 = v2791 << 2 as u64;
    let mut v2795: u32 = v2794.wrapping_add(1226064800u32);
    let mut v2796: u32 = v2795.wrapping_sub(v2793);
    let mut v2797: u32 = (v2786 as u64 >> 2 as u64)
        as u32;
    let mut v2798: u32 = (v2786 as u64 >> 1 as u64)
        as u32;
    let mut v2799: u32 = v2786 & 632586586u32;
    let mut v2800: u32 = v2798.wrapping_sub(v2799);
    let mut v2801: u32 = v2800.wrapping_add(316293293u32);
    let mut v2802: u32 = v2780 ^ 1977261591u32;
    let mut v2803: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2802 as u64
    } else {
        (v2802 as u64)
            << (24 as u64 & 31 as u64)
            | v2802 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2804: u32 = v2798 & 2000093336u32;
    let mut v2805: u32 = v2796 ^ v2790;
    let mut v2806: u32 = v2805 ^ 1765608462u32;
    let mut v2807: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2806 as u64
    } else {
        (v2806 as u64)
            << (16 as u64 & 31 as u64)
            | v2806 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2808: u64 = temari_payload_read_sized::<8>(ctx, (*s).v796);
    let mut v2809: u32 = (v2447 as u64 >> 22 as u64)
        as u32;
    let mut v2810: u32 = v2809 & 1020u32;
    let mut v2811: u32 = v2810 ^ 332u32;
    let mut v2812: u64 = v2811 as u64;
    let mut v2813: u64 = v2812
        .wrapping_add(18446744072458567470 as u64);
    let mut v2814: u64 = v2813.wrapping_add(v2808);
    let mut v2815: u64 = temari_payload_read_sized::<4>(ctx, v2814);
    let mut v2816: u32 = v2815 as u32;
    let mut v2817: u32 = v2816 ^ 488623530u32;
    let mut v2818: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2817 as u64
    } else {
        (v2817 as u64)
            << (8 as u64 & 31 as u64)
            | v2817 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2819: u32 = v2797.wrapping_add(1000046668u32);
    let mut v2820: u32 = v2819.wrapping_sub(v2804);
    let mut v2821: u32 = v2801 ^ v2820;
    let mut v2822: u32 = v2821 ^ v2818;
    let mut v2823: u32 = v2822 ^ v2803;
    let mut v2824: u32 = v2823 ^ v2807;
    (*s).v2825 = v2824 ^ v2786;
    let mut v2826: u64 = v2747 >> 22 as u64;
    let mut v2827: u64 = v2826 & (1020 as u64);
    let mut v2828: u64 = v2827 ^ (12 as u64);
    let mut v2829: u64 = v2760.wrapping_add(v2828);
    let mut v2830: u64 = temari_payload_read_sized::<4>(ctx, v2829);
    let mut v2831: u64 = v2830 << 1 as u64;
    let mut v2832: u64 = v2831
        .wrapping_add(470770214 as u64);
    let mut v2833: u64 = v2832 & (1007921522 as u64);
    let mut v2834: u64 = v2830.wrapping_sub(v2833);
    let mut v2835: u32 = v2834 as u32;
    (*s).v2836 = v2835.wrapping_add(202474956u32);
    let mut v2837: u64 = (*s).v2664 << 1 as u64;
    (*s).v2838 = v2837 & (3761271378 as u64);
    return 2 as u32;
}

