#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_key_setup_2cfa57_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2cfa57_chunk_1(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_key_setup_2cfa57_state,
) -> u32 {
    let mut v1386: u32 = ((*s).v1384 as u64
        ^ (1914543554 as u64)) as u32;
    let mut v1387: u32 = (v1386 as u64 | (*s).v1385 as u64) as u32;
    let mut v1388: u32 = v1387 << 1 as u64;
    let mut v1389: u32 = v1388 & 3901615276u32;
    let mut v1390: u32 = v1387.wrapping_add(1950807638u32);
    let mut v1391: u32 = v1390.wrapping_sub(v1389);
    let mut v1392: u64 = prefix_read_sized::<8>(ctx, (*s).v533);
    let mut v1393: u64 = v1392
        .wrapping_add(1161 as u64);
    let mut v1394: u64 = prefix_read_sized::<1>(ctx, v1393);
    let mut v1395: u32 = v1394 as u32;
    let mut v1396: u32 = v1395 & 255u32;
    let mut v1397: u32 = v1396 ^ 50u32;
    let mut v1398: u32 = v1397 << 1 as u64;
    let mut v1399: u32 = v1398 & 420u32;
    let mut v1400: u32 = v1397.wrapping_add(880261842u32);
    let mut v1401: u32 = v1400.wrapping_sub(v1399);
    let mut v1402: u32 = v1391 ^ 1950807638u32;
    let mut v1403: u32 = v1401 ^ 880261842u32;
    let mut v1404: u32 = v1402 | v1403;
    let mut v1405: u32 = v1404 << 1 as u64;
    let mut v1406: u32 = v1405 & 16095956u32;
    let mut v1407: u32 = v1404.wrapping_sub(v1406);
    let mut v1408: u64 = prefix_read_sized::<8>(ctx, (*s).v762);
    let mut v1409: u64 = v1408
        .wrapping_add(1343 as u64);
    let mut v1410: u64 = prefix_read_sized::<1>(ctx, v1409);
    let mut v1411: u32 = v1410 as u32;
    let mut v1412: u32 = v1411 & 255u32;
    let mut v1413: u32 = v1412 ^ 50u32;
    let mut v1414: u32 = v1413 << 1 as u64;
    let mut v1415: u32 = v1414 & 30u32;
    let mut v1416: u32 = v1413.wrapping_sub(v1415);
    let mut v1417: u32 = v1407 << 8 as u64;
    let mut v1418: u32 = v1417.wrapping_add(2060282368u32);
    let mut v1419: u32 = v1418 ^ 2060282368u32;
    let mut v1420: u32 = v1419 & 398450432u32;
    let mut v1421: u32 = v1418 & 3151104u32;
    let mut v1422: u32 = v1420 ^ v1421;
    let mut v1423: u32 = v1419.wrapping_add(395299518u32);
    let mut v1424: u32 = v1422 << 1 as u64;
    let mut v1425: u32 = v1423.wrapping_sub(v1424);
    let mut v1426: u32 = (((*s).v1055 as u64) << 1 as u64)
        as u32;
    let mut v1427: u32 = v1426 & 77070336u32;
    let mut v1428: u32 = ((*s).v1055 as u64)
        .wrapping_add(1112319222 as u64) as u32;
    let mut v1429: u32 = v1428.wrapping_sub(v1427);
    let mut v1430: u32 = v1416 << 8 as u64;
    let mut v1431: u32 = v1430.wrapping_add(3689746176u32);
    let mut v1432: u32 = v1431 ^ 3689746176u32;
    let mut v1433: u32 = v1432 << 1 as u64;
    let mut v1434: u32 = v1433 & 1881413120u32;
    let mut v1435: u32 = v1432.wrapping_add(940706778u32);
    let mut v1436: u32 = v1435.wrapping_sub(v1434);
    let mut v1437: u32 = v1429 ^ 1112319222u32;
    let mut v1438: u32 = v1436 ^ 940706778u32;
    let mut v1439: u32 = v1438 | v1437;
    let mut v1440: u32 = v1439 << 1 as u64;
    let mut v1441: u32 = v1440 & 822555080u32;
    let mut v1442: u32 = v1439.wrapping_add(411277540u32);
    let mut v1443: u32 = v1442.wrapping_sub(v1441);
    let mut v1444: u64 = (*s)
        .v1254
        .wrapping_add(926 as u64);
    let mut v1445: u64 = prefix_read_sized::<1>(ctx, v1444);
    let mut v1446: u64 = v1445 & (255 as u64);
    let mut v1447: u64 = v1446 ^ (50 as u64);
    let mut v1448: u64 = v1447 << 1 as u64;
    let mut v1449: u64 = v1448 & (318 as u64);
    let mut v1450: u32 = v1425 ^ 395299518u32;
    let mut v1451: u64 = v1447.wrapping_sub(v1449);
    let mut v1452: u32 = v1451 as u32;
    let mut v1453: u32 = v1452.wrapping_add(1477324447u32);
    let mut v1454: u32 = v1453 ^ 1477324447u32;
    let mut v1455: u32 = v1450 | v1454;
    let mut v1456: u64 = v1455 as u64;
    let mut v1457: u64 = (*s)
        .v1010
        .wrapping_add(2716 as u64);
    let mut v1458: u64 = prefix_read_sized::<1>(ctx, v1457);
    let mut v1459: u32 = v1458 as u32;
    let mut v1460: u32 = v1459 & 255u32;
    let mut v1461: u32 = v1460 ^ 50u32;
    let mut v1462: u32 = v1461 << 1 as u64;
    let mut v1463: u32 = v1462 & 158u32;
    let mut v1464: u32 = v1461.wrapping_add(1931061071u32);
    let mut v1465: u32 = v1464.wrapping_sub(v1463);
    let mut v1466: u64 = (*s)
        .v1331
        .wrapping_add(979 as u64);
    let mut v1467: u64 = prefix_read_sized::<1>(ctx, v1466);
    let mut v1468: u32 = v1443 ^ 411277540u32;
    let mut v1469: u32 = ((*s).v490 as u64
        ^ (1432172990 as u64)) as u32;
    let mut v1470: u32 = v1468 | v1469;
    let mut v1471: u32 = v1470 << 1 as u64;
    let mut v1472: u32 = v1471 & 9081568u32;
    let mut v1473: u32 = v1470.wrapping_sub(v1472);
    let mut v1474: u32 = v1473 << 8 as u64;
    let mut v1475: u32 = v1474.wrapping_add(1162440704u32);
    let mut v1476: u32 = v1475 ^ 1162440704u32;
    let mut v1477: u32 = v1476 << 1 as u64;
    let mut v1478: u32 = v1477 & 3831156736u32;
    let mut v1479: u32 = v1476.wrapping_add(1915578382u32);
    let mut v1480: u32 = v1479.wrapping_sub(v1478);
    let mut v1481: u64 = prefix_read_sized::<8>(ctx, (*s).v247);
    let mut v1482: u32 = v1467 as u32;
    let mut v1483: u32 = v1482 << 16 as u64;
    let mut v1484: u32 = v1483 & 16711680u32;
    let mut v1485: u32 = v1484 ^ 4291624960u32;
    let mut v1486: u32 = v1485.wrapping_add(3573547008u32);
    let mut v1487: u32 = v1486 ^ 3573481472u32;
    let mut v1488: u32 = v1487 << 1 as u64;
    let mut v1489: u32 = v1488 & 26345472u32;
    let mut v1490: u32 = v1487.wrapping_add(164195356u32);
    let mut v1491: u32 = v1490.wrapping_sub(v1489);
    let mut v1492: u64 = prefix_read_sized::<8>(ctx, (*s).v359);
    let mut v1493: u32 = v1492 as u32;
    let mut v1494: u32 = v1493 << 8 as u64;
    let mut v1495: u32 = v1494 ^ 147150336u32;
    let mut v1496: u32 = v1495 << 1 as u64;
    let mut v1497: u32 = v1496 & 1470597120u32;
    let mut v1498: u32 = v1495.wrapping_add(735298638u32);
    let mut v1499: u32 = v1498.wrapping_sub(v1497);
    let mut v1500: u64 = prefix_read_sized::<8>(ctx, (*s).v296);
    let mut v1501: u32 = v1491 ^ 164195356u32;
    let mut v1502: u32 = v1499 ^ 735298638u32;
    let mut v1503: u32 = v1501 | v1502;
    let mut v1504: u32 = v1503 << 1 as u64;
    let mut v1505: u32 = v1504 & 1610395246u32;
    let mut v1506: u32 = v1503.wrapping_add(805197623u32);
    let mut v1507: u32 = v1506.wrapping_sub(v1505);
    let mut v1508: u32 = v1480 ^ 1915578382u32;
    let mut v1509: u32 = v1465 ^ 1931061071u32;
    let mut v1510: u32 = v1508 | v1509;
    let mut v1511: u64 = v1510 as u64;
    let mut v1512: u64 = v1408
        .wrapping_add(1616 as u64);
    let mut v1513: u64 = prefix_read_sized::<1>(ctx, v1512);
    let mut v1514: u32 = v1513 as u32;
    let mut v1515: u32 = v1514 & 255u32;
    let mut v1516: u32 = v1515 ^ 50u32;
    let mut v1517: u32 = v1516 << 1 as u64;
    let mut v1518: u32 = v1517 & 442u32;
    let mut v1519: u32 = v1516.wrapping_add(1611229149u32);
    let mut v1520: u32 = v1519.wrapping_sub(v1518);
    let mut v1521: u32 = v1507 ^ 805197623u32;
    let mut v1522: u32 = v1520 ^ 1611229149u32;
    let mut v1523: u32 = v1521 | v1522;
    let mut v1524: u32 = v1523 << 1 as u64;
    let mut v1525: u32 = v1524 & 10957010u32;
    let mut v1526: u32 = v1523.wrapping_sub(v1525);
    let mut v1527: u32 = v1526 << 8 as u64;
    let mut v1528: u32 = v1527.wrapping_add(3549980928u32);
    let mut v1529: u32 = v1528 ^ 3549980928u32;
    let mut v1530: u32 = v1529 << 1 as u64;
    let mut v1531: u32 = v1530 & 319271424u32;
    let mut v1532: u32 = v1529.wrapping_add(159635937u32);
    let mut v1533: u32 = v1532.wrapping_sub(v1531);
    let mut v1534: u64 = (*s)
        .v1254
        .wrapping_add(4658 as u64);
    let mut v1535: u64 = prefix_read_sized::<1>(ctx, v1534);
    let mut v1536: u32 = v1535 as u32;
    let mut v1537: u32 = v1536 & 255u32;
    let mut v1538: u32 = v1537 ^ 50u32;
    let mut v1539: u32 = v1538 << 1 as u64;
    let mut v1540: u32 = v1539 & 172u32;
    let mut v1541: u32 = v1538.wrapping_add(1108330326u32);
    let mut v1542: u32 = v1541.wrapping_sub(v1540);
    let mut v1543: u32 = v1533 ^ 159635937u32;
    let mut v1544: u32 = v1542 ^ 1108330326u32;
    let mut v1545: u32 = v1543 | v1544;
    let mut v1546: u64 = v1545 as u64;
    let mut v1547: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v1548: u64 = prefix_read_sized::<8>(ctx, v1547);
    let mut v1549: u32 = v1548 as u32;
    let mut v1550: u64 = v1548 << 32 as u64;
    let mut v1551: u64 = (*s)
        .p1
        .wrapping_add(29520 as u64);
    let mut v1552: u64 = (v1550 as i64 >> 30 as u64)
        as u64;
    let mut v1553: u64 = v1552.wrapping_add(v1551);
    let mut v1554: u64 = prefix_read_sized::<4>(ctx, v1553);
    let mut v1555: u64 = v1554 << 32 as u64;
    let mut v1556: u64 = (v1555 as i64 >> 32 as u64)
        as u64;
    let mut v1557: u64 = (*s)
        .p1
        .wrapping_add(2947671 as u64);
    let mut v1558: u64 = v1557.wrapping_add(v1556);
    let mut v1559: u32 = v1549.wrapping_add(6u32);
    let mut v1560: u8 = ((v1549
        > 4294967289 as u64 as u32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v1561: u32 = v1549 ^ 4294967295u32;
    let mut v1562: u32 = v1559 & v1561;
    let mut v1563: u8 = ((v1559 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1564: u8 = v1559 as u8;
    let mut v1565: u8 = (v1564 as u64 >> 4 as u64)
        as u8;
    let mut v1566: u8 = v1565 ^ v1564;
    let mut v1567: u8 = (v1566 as u64 >> 2 as u64)
        as u8;
    let mut v1568: u8 = v1567 ^ v1566;
    let mut v1569: u8 = (v1568 as u64 >> 1 as u64)
        as u8;
    let mut v1570: u8 = v1569 ^ v1568;
    let mut v1571: u64 = v1559 as u64;
    let mut v1572: u64 = prefix_read_sized::<8>(ctx, (*s).v145);
    let mut v1573: u64 = v1572 << 1 as u64;
    let mut v1574: u64 = v1573 & (4294967294 as u64);
    let mut v1575: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<4>(ctx, v1575, v1574);
    let mut v1577: u64 = v1481 << 1 as u64;
    let mut v1578: u64 = v1577 & (4294967294 as u64);
    let mut v1579: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<4>(ctx, v1579, v1578);
    let mut v1581: u64 = v1500 << 1 as u64;
    let mut v1582: u64 = v1581 & (4294967294 as u64);
    let mut v1583: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551032 as u64);
    prefix_write_sized::<4>(ctx, v1583, v1582);
    let mut v1585: u64 = prefix_read_sized::<8>(ctx, (*s).v391);
    let mut v1586: u64 = v1585 << 1 as u64;
    let mut v1587: u64 = v1586 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v30, v1587);
    let mut v1589: u64 = prefix_read_sized::<8>(ctx, (*s).v447);
    let mut v1590: u64 = v1589 << 1 as u64;
    let mut v1591: u64 = v1590 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v37, v1591);
    let mut v1593: u64 = prefix_read_sized::<8>(ctx, (*s).v461);
    let mut v1594: u64 = v1593 << 1 as u64;
    let mut v1595: u64 = v1594 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v44, v1595);
    let mut v1597: u64 = prefix_read_sized::<8>(ctx, (*s).v593);
    let mut v1598: u64 = v1597 << 1 as u64;
    let mut v1599: u64 = v1598 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v51, v1599);
    let mut v1601: u64 = prefix_read_sized::<8>(ctx, (*s).v621);
    let mut v1602: u64 = v1601 << 1 as u64;
    let mut v1603: u64 = v1602 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v58, v1603);
    let mut v1605: u64 = prefix_read_sized::<8>(ctx, (*s).v777);
    let mut v1606: u64 = v1605 << 1 as u64;
    let mut v1607: u64 = v1606 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v65, v1607);
    let mut v1609: u64 = prefix_read_sized::<8>(ctx, (*s).v802);
    let mut v1610: u64 = v1609 << 1 as u64;
    let mut v1611: u64 = v1610 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v214, v1611);
    let mut v1613: u64 = prefix_read_sized::<8>(ctx, (*s).v1003);
    let mut v1614: u64 = v1613 << 1 as u64;
    let mut v1615: u64 = v1614 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v249, v1615);
    let mut v1617: u64 = prefix_read_sized::<8>(ctx, (*s).v1008);
    let mut v1618: u64 = v1617 << 1 as u64;
    let mut v1619: u64 = v1618 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v133, v1619);
    let mut v1621: u64 = prefix_read_sized::<8>(ctx, (*s).v1024);
    let mut v1622: u64 = v1621 << 1 as u64;
    let mut v1623: u64 = v1622 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v112, v1623);
    let mut v1625: u64 = prefix_read_sized::<8>(ctx, (*s).v1104);
    let mut v1626: u64 = v1625 << 1 as u64;
    let mut v1627: u64 = v1626 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v284, v1627);
    let mut v1629: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550272 as u64);
    prefix_write_sized::<8>(ctx, v1629, (*s).v1169);
    let mut v1631: u32 = (((*s).v1168 as u64) << 1 as u64)
        as u32;
    let mut v1632: u64 = v1631 as u64;
    prefix_write_sized::<4>(ctx, (*s).v298, v1632);
    let mut v1634: u64 = prefix_read_sized::<8>(ctx, (*s).v1242);
    let mut v1635: u64 = v1634 << 1 as u64;
    let mut v1636: u64 = v1635 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v105, v1636);
    let mut v1638: u64 = prefix_read_sized::<8>(ctx, (*s).v1355);
    let mut v1639: u64 = v1638 << 1 as u64;
    let mut v1640: u64 = v1639 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, (*s).v235, v1640);
    let mut v1642: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549856 as u64);
    prefix_write_sized::<8>(ctx, v1642, (*s).v1369);
    let mut v1644: u32 = (((*s).v1368 as u64) << 1 as u64)
        as u32;
    let mut v1645: u64 = v1644 as u64;
    prefix_write_sized::<4>(ctx, (*s).v70, v1645);
    let mut v1647: u64 = (*s)
        .v8
        .wrapping_add(18446744073709546968 as u64);
    prefix_write_sized::<8>(ctx, v1647, v1456);
    let mut v1649: u32 = v1455 << 1 as u64;
    let mut v1650: u64 = v1649 as u64;
    prefix_write_sized::<4>(ctx, (*s).v312, v1650);
    let mut v1652: u64 = (*s)
        .v8
        .wrapping_add(18446744073709546944 as u64);
    prefix_write_sized::<8>(ctx, v1652, v1511);
    let mut v1654: u32 = v1510 << 1 as u64;
    let mut v1655: u64 = v1654 as u64;
    prefix_write_sized::<4>(ctx, (*s).v331, v1655);
    let mut v1657: u32 = v1545 << 1 as u64;
    let mut v1658: u64 = v1657 as u64;
    let mut v1659: u64 = (*s)
        .p1
        .wrapping_add(2953920 as u64);
    let mut v1660: u64 = v1558.wrapping_sub((*s).p1);
    *(*s).p0 = 2113332627 as u64;
    *(*s).v1 = (*s).v1369;
    *(*s).v2 = v1571;
    *(*s).v3 = v1659;
    *(*s).v4 = v1558;
    *(*s).v6 = v1511;
    *(*s).v7 = (*s).v8;
    *(*s).v9 = (*s).v10;
    *(*s).v11 = v1551;
    *(*s).v13 = v1500;
    *(*s).v15 = v1613;
    *(*s).v17 = v1546;
    *(*s).v19 = v1658;
    *(*s).v20 = v1593;
    *(*s).v22 = v1481;
    *(*s).v24 = v1572;
    let mut v1677: u8 = v1570 << 2 as u64;
    let mut v1678: u8 = v1677 & 4u8;
    let mut v1679: u8 = v1560;
    let mut v1680: u8 = v1678 | v1679;
    let mut v1681: u8 = v1680 ^ 4u8;
    let mut v1682: u64 = v1681 as u64;
    let mut v1683: u64 = (if v1563 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1684: u32 = (v1559 as u64 >> 24 as u64)
        as u32;
    let mut v1685: u32 = v1684 & 128u32;
    let mut v1686: u64 = v1685 as u64;
    let mut v1687: u32 = (v1562 as u64 >> 20 as u64)
        as u32;
    let mut v1688: u32 = v1687 & 2048u32;
    let mut v1689: u64 = v1688 as u64;
    let mut v1690: u64 = v1683 | v1686;
    let mut v1691: u64 = v1690 | v1689;
    let mut v1692: u64 = v1691 | v1682;
    *(*s).v26 = v1692;
    *(*s).v27 = 2245 as u64;
    (*s).result = v1660;
    return 0xffffffff as u32;
}
