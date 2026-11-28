//! BT18-083 LordKnightmon ACE（ロードナイトモンACE） — Digimon / Purple·Black / Lv.6 / DP 12000 / play cost 7 / Mega / Virus /
//!   [Holy Warrior][Royal Knight].
//! Digivolve: Purple·Black Lv.5: Cost 4.
//! Effect: [Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying
//!           the cost.)
//!         [When Digivolving] You may play 1 level 5 or lower Digimon card with [Knightmon] in its text
//!           from your hand or trash without paying the cost.
//!         [All Turns] All Digimon with as much or less DP as this Digimon gain ＜Collision＞.
//! Special Rule: ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!           than those, lose 4 memory.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_083::PLAY_GATE;

/// "level 5 or lower Digimon card with [Knightmon] in its text" (Q6051).
fn knightmon_text_le5_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && crate::card_query::catalog::bt18_083::TEXT_KNIGHTMON.matches(&d)
}

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT18-083");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[When Digivolving]`: optionally play 1 Lv≤5 [Knightmon]-text Digimon from hand or trash for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        knightmon_text_le5_digimon,
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT18-083",
    name: "ロードナイトモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed Purple·Black Lv.5 cost-4 = TWO single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    also_named: &["ロードナイトモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "[Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 5 or lower Digimon card with [Knightmon] in its text from your hand or trash without paying the cost.",
                "【進化時】自分の手札/トラッシュから、「ナイトモン」の記述があるLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌/廢卡區中，1張有記載「騎士獸」Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌/废弃区中，不支付费用登场1张记述有“骑士兽”且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
    ],
    persistent: &[
        // [All Turns]: friendly Digimon with DP at most this Digimon's gain Collision.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(|card| card.is_digimon()),
            turn: TurnScope::Always,
            apply: PersistentApply::SourceDpThresholdGrant {
                grants: &[Modifier::Keyword(Property::Collision)],
            },
        },
        // [All Turns]: every OPPONENT Digimon with effective DP ≤ this Digimon's gains ＜Collision＞.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|card, _| card.is_digimon()),
            turn: TurnScope::Always,
            apply: PersistentApply::SourceDpThresholdGrant {
                grants: &[Modifier::Keyword(Property::Collision)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 [Knightmon]-text Digimon (playable by [When Digivolving]).
    static KNIGHT4: CardDef = CardDef {
        number: "T-K4",
        name: "パイルボルケーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        // "[Knightmon] in its text" — name-proxied; use an alias so name_contains hits "Knightmon".
        also_named: &["ナイトモン Squad"],
        ..CardDef::EMPTY
    };
    // A LOW-DP friendly + opponent Digimon (≤ 12000 → gain ＜Collision＞).
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A HIGH-DP Digimon (> 12000 → does NOT gain ＜Collision＞).
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn dual_colour_digivolve_is_or_not_and() {
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1)
        );
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(crate::test_name_is(&CARD, "ロードナイトモン"));
        assert!(crate::test_name_is(&CARD, "ロードナイトモンACE"));
    }

    // [All Turns]: a ≤12000-DP Digimon on BOTH sides gains ＜Collision＞; a >12000 one does not.
    #[test]
    fn collision_granted_to_both_sides_le_dp() {
        let reg = Registry::new(vec![&CARD, &LOW, &HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-083"], false)); // 12000 DP source
        g.players[0].battle.push(inst(2, &["T-LOW"], false)); // friendly 5000 ≤ 12000
        g.players[1].battle.push(inst(3, &["T-LOW"], false)); // opponent 5000 ≤ 12000
        g.players[1].battle.push(inst(4, &["T-HIGH"], false)); // opponent 15000 > 12000
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "self (DP == DP → ≤) gains ＜Collision＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Collision),
            "friendly ≤-DP Digimon gains ＜Collision＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 3, Property::Collision),
            "opponent ≤-DP Digimon gains ＜Collision＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 4, Property::Collision),
            "the >-DP opponent does NOT gain ＜Collision＞"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: a legal Lv.5 source blast-digivolves into the ACE for free.
    #[test]
    fn blast_digivolve_into_self() {
        let reg = Registry::new(vec![&CARD, &LV5, &JUNK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window during their attack
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"], false)); // a Lv.5 purple source (legal blast source)
        g.players[0].hand = vec!["BT18-083".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 2];
        g.players[1].battle.push(inst(10, &["T-L5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut blasted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(blasted, "the blast source was offered");
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-083"),
            "blast-digivolved into the ACE"
        );
    }

    // [When Digivolving]: optionally play a Lv≤5 [Knightmon]-text Digimon from trash for free.
    #[test]
    fn digivolving_plays_knightmon_text_from_trash() {
        let reg = Registry::new(vec![&CARD, &LV5, &KNIGHT4, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"], false)); // Lv.5 purple source
        g.players[0].hand = vec!["BT18-083".into()];
        g.players[0].trash = vec!["T-K4".into()]; // a [Knightmon]-text Lv.4 Digimon in trash
        g.players[0].deck = vec!["T-JUNK".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    let pick = labels.iter().position(|l| l.en.contains('4')).unwrap_or(0);
                    e.answer_choice(Answer::Number(pick as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-K4")),
            "the [Knightmon]-text Digimon was played from trash for free"
        );
    }
}
