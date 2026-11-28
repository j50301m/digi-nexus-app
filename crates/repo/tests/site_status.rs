use chrono::{Duration, Utc};
use repo::site_status;
use sea_orm::Database;
use uuid::Uuid;

#[tokio::test]
#[ignore = "requires an empty isolated migrated SITE_STATUS_TEST_DATABASE_URL"]
async fn visitors_and_bot_views_expire_without_losing_the_distinct_browser_total() {
    let db = Database::connect(
        std::env::var("SITE_STATUS_TEST_DATABASE_URL").expect("isolated database"),
    )
    .await
    .unwrap();
    let now = Utc::now();
    let mut ids = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()].into_iter();
    let (a, b, c) = (
        ids.next().unwrap(),
        ids.next().unwrap(),
        ids.next().unwrap(),
    );
    for (id, minutes_ago, present, country) in [
        (a, 1439, false, Some("TW")),
        (a, 50, false, Some("JP")),
        (a, 2, true, Some("JP")),
        (b, 7, true, None),
        (b, 2, false, None),
        (c, 1430, false, None),
        (c, 100, false, Some("US")),
    ] {
        site_status::report_visit(
            &db,
            id,
            Some(now - Duration::minutes(minutes_ago)),
            present,
            country,
        )
        .await
        .unwrap();
    }
    let (one, two) = tokio::join!(
        site_status::report_visit(&db, a, Some(now), true, Some("JP")),
        site_status::report_visit(&db, a, Some(now), true, Some("JP")),
    );
    one.unwrap();
    two.unwrap();
    let sample = site_status::visitors(&db, Some(now)).await.unwrap();
    assert_eq!((sample.total, sample.online), (3, 1));
    assert_eq!(*sample.origins.get("TW").unwrap(), 1);
    assert_eq!(*sample.origins.get("US").unwrap(), 1);
    assert_eq!(*sample.origins.get("XX").unwrap(), 1);
    assert!(sample.since > 0);

    let bot = Uuid::new_v4();
    site_status::report_bot_view(&db, bot, Some(now))
        .await
        .unwrap();
    site_status::report_bot_view(&db, bot, Some(now))
        .await
        .unwrap();
    assert_eq!(
        site_status::active_bot_views(&db, Some(now))
            .await
            .unwrap()
            .matches,
        vec![bot]
    );

    // A concurrent report replacing the latest visible row is still recent at the sample.
    site_status::report_visit(&db, b, Some(now - Duration::minutes(1)), true, None)
        .await
        .unwrap();
    assert_eq!(
        site_status::visitors(&db, Some(now)).await.unwrap().online,
        2
    );
    let newer = now + Duration::milliseconds(1);
    site_status::report_visit(&db, b, Some(newer), true, None)
        .await
        .unwrap();
    assert_eq!(
        site_status::visitors(&db, Some(now)).await.unwrap().online,
        2
    );
    let racing_bot = Uuid::new_v4();
    site_status::report_bot_view(&db, racing_bot, Some(now - Duration::minutes(1)))
        .await
        .unwrap();
    site_status::report_bot_view(&db, racing_bot, Some(newer))
        .await
        .unwrap();
    assert!(
        site_status::active_bot_views(&db, Some(now))
            .await
            .unwrap()
            .matches
            .contains(&racing_bot)
    );

    let later = now + Duration::minutes(6);
    site_status::expire(&db, Some(later)).await.unwrap();
    let expired = site_status::visitors(&db, Some(later)).await.unwrap();
    assert_eq!((expired.total, expired.online), (3, 0));
    assert_eq!(expired.since, sample.since);
    assert!(!expired.origins.contains_key("TW"));
    assert_eq!(*expired.origins.get("JP").unwrap(), 1);
    assert!(
        site_status::active_bot_views(&db, Some(later))
            .await
            .unwrap()
            .matches
            .is_empty()
    );
    site_status::report_bot_view(&db, bot, Some(later))
        .await
        .unwrap();
    assert_eq!(
        site_status::active_bot_views(&db, Some(later))
            .await
            .unwrap()
            .matches,
        vec![bot]
    );
}
