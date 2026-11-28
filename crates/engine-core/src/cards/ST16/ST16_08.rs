//! ST16-08 Garurumon（ガルルモン） — Purple Digimon, Lv.4, DP 5000, play cost 6, Champion, [Beast], Vaccine.
//! Digivolve: Lv.3 Purple: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Gabumon] in name: Cost 2
//!         [Security] You may play 1 [Gabumon] or 1 Tamer card with [Matt Ishida] in its name from
//!           your hand or trash without paying the cost.
//!         [When Digivolving] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your
//!           hand.
//! Inherited: [When Attacking][Once Per Turn] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash
//!           1 card in your hand.
//! Security: (the `[Security]` box above)
//!
//! - digivolve: TWO lines: the printed purple Lv.3 cost-2 cost-area line, plus —
//!   The `[Special Digivolution Condition] Lv.3 w/[Gabumon] in name: Cost 2` is a SECOND line
//!   The earlier note dropped it on the claim that "every [Gabumon] is itself a purple
//!   Lv.3"; **13 implemented Lv.3 [Gabumon] are not purple** (BT1-029, ST2-03, ST8-02, EX1-011,
//!   EX9-014, BT9-020 X Antibody, …). The condition names no colour, so it is colourless.
//! - effect[0] `[Security]`: optionally play 1 [Gabumon] OR a [Matt Ishida] Tamer from hand/trash
//!   for free (`common::play_one_card_from_zones` over the mixed Digimon/Tamer predicate). Mirror
//!   of ST15-08 Greymon's `[Security]`.
//! - effect[1] `[When Digivolving]` = shared `draw_one_then_trash_one` body.
//! - inherited `[When Attacking][Once Per Turn]` `When::WhenAttacking` = the same shared
//!   `draw_one_then_trash_one` body.

use crate::card_query::catalog::st16_08 as query;
use crate::cards::prelude::*;

/// ST16-08 Garurumon `[Security]` predicate: "1 [Gabumon] OR 1 Tamer card with [Matt Ishida] in its
/// name". `[Gabumon]` is the exact-name Digimon (§A7 alias-aware, via `name_is`), the Tamer is
/// name-CONTAINS. Mirror of `common::agumon_or_tai_tamer`.
fn gabumon_or_matt_tamer(d: LiveCard<'_>) -> bool {
    (d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_GABUMON.matches(&d))
        || (d.printed_card_type() == CardType::Tamer && query::NAME_CONTAINS_2.matches(&d))
}

use crate::decision::prompt::catalog::st16_08::PLAY_GATE;

fn security_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        gabumon_or_matt_tamer,
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST16-08",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            // The printed [Special Digivolution Condition] names NO colour, so this line
            // must not inherit the cost-area line's one.
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: Some("ガブモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
                "【進化時】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
                "【進化時】《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方手牌1張。",
                "【进化时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
                "【アタック時】[ターンに1回]≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
                "【攻擊時】［每回合1次］《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Gabumon] or 1 Tamer card with [Matt Ishida] in its name from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札かトラッシュから、「ガブモン」か名称に「石田ヤマト」を含むテイマーカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方的手牌或廢卡區中，1張「加布獸」或名稱包含「石田大和」的馴獸師卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“加布兽”或名称中包含“石田大和”的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GABUMON: CardDef = CardDef {
        number: "ST16-03",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MATT: CardDef = CardDef {
        number: "ST16-T",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OTHER3: CardDef = CardDef {
        number: "T-OTH3",
        name: "Other3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolves_from_a_gabumon_named_lv3_via_the_special_line() {
        let reg = Registry::new(vec![&CARD, &GABUMON, &OTHER3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST16-03"])); // Gabumon
        g.players[0].battle.push(stack_of(2, &["T-OTH3"])); // another purple Lv.3
        g.players[0].hand = vec!["ST16-08".into()];
        g.players[0].deck = vec!["T-OTH3".into()]; // for the [When Digivolving] ＜Draw 1＞
        // Purple Lv.3 is legal by colour; Gabumon additionally meets the name condition.
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                })
        );
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 2,
                })
        );
        let mut e = Engine::new(g, &reg);
        // Choose the Gabumon name condition, then answer the When Digivolving trash pick.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::DigivolveCost
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseMode { labels, .. }
                if labels.len() == 2 && labels[1].en.contains("[Gabumon]")));
        assert_eq!(
            e.answer_choice(Answer::Number(1)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "cost 2 paid (5 → 3)");
        let inst = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap();
        assert_eq!(inst.stack_top().map(String::as_str), Some("ST16-08"));
    }

    #[test]
    fn security_plays_a_gabumon_from_hand_for_free() {
        // p0 attacks p1; p1's security = Garurumon → its [Security] offers playing a Gabumon free.
        let reg = Registry::new(vec![&CARD, &GABUMON, &MATT, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ATK"]));
        g.players[1].security = vec!["ST16-08".into()];
        g.players[1].hand = vec!["ST16-03".into(), "ST16-T".into()]; // Gabumon + Matt Ishida
        g.next_iid = 50;
        let mut e = Engine::new(g, &reg);
        // Attack the player → security check reveals Garurumon → [Security] offers the free play.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Gate: "play 1 [Gabumon] or [Matt Ishida] for free?" → yes.
        // The [Security] play offers BOTH the Gabumon (Digimon) and Matt Ishida (Tamer); pick Gabumon.
        let mut r = e.answer_choice(Answer::Indices(vec![0]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Indices(vec![]));
        }
        let c = e.committed();
        // Gabumon entered p1's battle area for free (memory unchanged on p1's account).
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST16-03".to_string()])
        );
        assert!(!c.players[1].hand.iter().any(|x| x == "ST16-03"));
    }

    // box #2 inherited [When Attacking][OPT] (real drive): Garurumon sits UNDER the attacking top,
    // so its inherited box runs — ＜Draw 1＞, then trash 1 card in hand.
    #[test]
    fn inherited_when_attacking_draws_then_trashes_one() {
        // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
        static SEC_TAMER: CardDef = CardDef {
            number: "T-STM",
            name: "Sectamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GABUMON, &OTHER3, &ATTACKER, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        // Garurumon is the DIGIVOLUTION card; T-ATK is the active top.
        let mut host = stack_of(1, &["ST16-08", "T-ATK"]);
        host.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(host);
        g.players[0].deck = vec!["T-OTH3".into()]; // the ＜Draw 1＞
        g.players[1].security = vec!["T-STM".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0])], // trash the just-drawn card (the only hand card)
        );
        let c = e.committed();
        assert!(c.players[0].deck.is_empty(), "＜Draw 1＞ took the deck top");
        assert!(
            c.players[0].hand.is_empty(),
            "and the hand card was trashed after"
        );
        assert_eq!(c.players[0].trash, vec!["T-OTH3".to_string()]);
    }
}
