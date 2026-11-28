//! BT17-007 Agumon（アグモン） — Red Digimon / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Reptile].
//! Digivolve: Red/Blue Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] [Koromon]: Cost 0
//!         [Start of Your Main Phase] If you have a Tamer with [Tai Kamiya] in its name, return 1
//!         card with [Garurumon], [Greymon] or [Omnimon] in its name from your trash to the hand.
//! Inherited: [End of Your Turn] This Digimon and another of your Digimon may DNA digivolve into a
//!            Digimon card in the hand.
//! Q&A:
//!   Q2706: even with 2 Tamers named [Tai Kamiya], you return only 1 card.
//!   Q2707-9: the inherited DNA digivolve does NOT ignore the digivolution requirements (only into a
//!            hand card with [DNA Digivolution] whose specified Digimon match the chosen pair) —
//!            handled by `common::end_of_turn_granted_dna` (re-validates via `dna_cost`).
//!
//! - digivolve: printed Red/Blue Lv.2 cost 0 PLUS the special line `[Digivolve] [Koromon]: Cost 0`
//!   (`name_exact: "コロモン"`).
//! - `[Start of Your Main Phase]`: gated on having a Tamer with [Tai Kamiya] in its name in play.
//!   Return EXACTLY 1 (Q2706) trash card whose name contains [Garurumon]/[Greymon]/[Omnimon] to the
//!   hand (mandatory single pick when a candidate exists; forced when one).
//! - inherited `[End of Your Turn]` granted DNA digivolve: `common::end_of_turn_granted_dna`.

use crate::card_query::catalog::bt17_007 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_007::RETURN_PICK;

/// "with [Garurumon], [Greymon] or [Omnimon] in its name" — name CONTAINS (alias-aware), any card type.
fn ggo_name(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_GARURUMON.matches(&d)
        || query::NAME_CONTAINS_GREYMON.matches(&d)
        || query::NAME_CONTAINS_OMNIMON.matches(&d)
}

/// "you have a Tamer with [Tai Kamiya] in its name" — a controller's battle-area Tamer.
fn has_tai_tamer(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    {
        ctx.game.battle(p).any(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_CONTAINS_4))
        })
    }
}

fn start_main_return(ctx: &Ctx) -> RunResult {
    if !has_tai_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(ggo_name))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Q2706: return EXACTLY 1 (a single forced/labeled pick).
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(index, _)) = cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![index],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-007",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("コロモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] This Digimon and another of your Digimon may DNA digivolve into a Digimon card in the hand.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにジョグレス進化できる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，可以合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】可以将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a Tamer with [Tai Kamiya] in its name, return 1 card with [Garurumon], [Greymon] or [Omnimon] in its name from your trash to the hand.",
                "【自分のメインフェイズ開始時】名称に「八神太一」を含む自分のテイマーがいるなら、自分のトラッシュから、名称に「ガルルモン」/「グレイモン」/「オメガモン」を含むカード1枚を手札に戻す。",
                "【我方主要階段開始時】若場上存在我方名稱包含「八神太一」的馴獸師，從我方廢卡區中，將1張名稱包含「加魯魯獸」/「暴龍獸」/「奧米加獸」的卡片放回手牌。",
                "【我方的主要阶段开始时】若我方场上存在名称中包含“八神太一”的驯兽师，则从我方的废弃区中，将1张名称中包含“加鲁鲁兽”/“暴龙兽”/“奥米加兽”的卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_return(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_granted_dna(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OTH",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OMNIMON: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main]: with a [Tai Kamiya] Tamer, return EXACTLY 1 [Greymon]-name card from trash.
    #[test]
    fn start_main_returns_one_ggo_card() {
        let reg = Registry::new(vec![&CARD, &TAI, &GREYMON, &OMNIMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main triggers [Start of Your Main]
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["BT17-007"]));
        g.players[0].battle.push(on_field(2, &["T-TAI"])); // the Tai Tamer
        g.players[0].trash = vec!["T-GREY".into(), "T-OMNI".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        let mut returned = None;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    // PLAIN is not a candidate; only the GGO-name cards are options.
                    assert_eq!(
                        options.len(),
                        2,
                        "only [Greymon]/[Omnimon] cards offered, not Plainmon"
                    );
                    returned = Some(options[0].clone());
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(returned.is_some(), "a return pick was offered");
        let c = e.committed();
        // EXACTLY one GGO card returned to hand (Q2706 — only 1 even though 2 were eligible).
        let hand_ggo = c.players[0]
            .hand
            .iter()
            .filter(|x| *x == "T-GREY" || *x == "T-OMNI")
            .count();
        assert_eq!(hand_ggo, 1, "returned exactly 1 (Q2706)");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLN"),
            "Plainmon stays in trash"
        );
    }

    // [Start of Your Main]: NO [Tai Kamiya] Tamer → no return.
    #[test]
    fn no_tai_tamer_no_return() {
        let reg = Registry::new(vec![&CARD, &OTHER_TAMER, &GREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["BT17-007"]));
        g.players[0].battle.push(on_field(2, &["T-OTH"])); // non-Tai Tamer
        g.players[0].trash = vec!["T-GREY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut picks = 0;
        while r == StepResult::AwaitDecision {
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseCards { .. }
            ) {
                picks += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(picks, 0, "no Tai Tamer → no return pick");
        assert!(
            e.committed().players[0].trash.iter().any(|x| x == "T-GREY"),
            "Greymon stays in trash"
        );
    }

    // The special line [Koromon]: Cost 0 is registered (a [Koromon] base is a legal source at cost 0).
    #[test]
    fn koromon_special_line_accepts() {
        static KOROMON: CardDef = CardDef {
            number: "T-KORO",
            name: "コロモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green], // off-colour: only the name-exact line accepts it, at cost 0
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        use crate::sim::Reader;
        let reg = Registry::new(vec![&CARD, &KOROMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, &["T-KORO"]));
        g.players[0].hand = vec!["BT17-007".into()];
        let reader = Reader::new(&g, &reg);
        assert!(
            reader.can_digivolve(0, 0, 1),
            "the [Koromon] special line lets Agumon digivolve over a Koromon"
        );
    }

    // box1 inherited [End of Your Turn]: Agumon + another own Digimon DNA digivolve into a
    // hand card — via `common::end_of_turn_granted_dna`.
    #[test]
    fn end_of_turn_grants_dna_into_hand_card() {
        // The inherited box is only live while BT17-007 sits BURIED (not the stack top, §4-3-3) —
        // a plain Lv.4 top on top of it.
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static PARTNER: CardDef = CardDef {
            number: "T-PART",
            name: "Partnermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static DNARES: CardDef = CardDef {
            number: "T-DNARES",
            name: "DnaResultmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            // The left slot matches by the host's EFFECTIVE (top-of-stack) identity — `T-TOP`
            // (Red Lv.4), not the buried `BT17-007` — since digivolution requirements read the
            // current top card, not what's buried underneath it.
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Red),
                    level: Some(4),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Green),
                    level: Some(3),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &PARTNER, &DNARES]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // memory already settled — Pass opens the [End of Your Turn] window
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-007", "T-TOP"]));
        g.players[0].battle.push(on_field(2, &["T-PART"]));
        g.players[0].hand = vec!["T-DNARES".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1, 2])))), // hand target + host + partner
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DNARES")),
            "the granted DNA digivolve produced the hand result on the field"
        );
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-DNARES"),
            "the DNA result left the hand"
        );
    }
}
