//! BT9-080 Raguelmon（ラグエルモン） — Purple/Yellow Digimon, Lv.6, DP 12000, play cost 12, Mega, [Unknown], Unknown.
//! Digivolve: Purple/Yellow Lv.5: Cost 4.
//! Effect: [On Play] Play 1 purple or yellow Digimon card with 6000 DP or less from your trash
//!         without paying its memory cost. If you have 1 or fewer security cards, you may play 1
//!         level 6 or lower Digimon card with [Angel] or [Fallen Angel] in its traits from your trash
//!         without paying its memory cost instead.
//!         [End of Your Turn] You may DNA digivolve this Digimon and one of your other Digimon in
//!         play into a Digimon card in your hand for its DNA digivolve cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]`: the BASE play is "Play 1 purple/yellow Digimon with DP ≤6000 from your
//!   trash for free" (mandatory if a candidate exists). Q1873/Q1874: with ≤1 security card you may
//!   INSTEAD play 1 level-≤6 [Angel]/[Fallen Angel]-trait Digimon from your trash for free — a §15-9
//!   CHOICE between the two pools (offered as a labeled mode pick ONLY when ≤1 security AND an Angel
//!   candidate exists; otherwise just the base play). Each chosen play is a mandatory pick of WHICH
//!   trash card to play (`Op::PlayCardFromZone { Trash, free: true }`). No candidate in the chosen
//!   pool ⇒ nothing.
//! - effect[1] `[End of Your Turn]`: `common::end_of_turn_granted_dna` — optionally DNA-digivolve THIS
//!   Digimon + 1 other friendly Digimon into a hand DNA card for its DNA cost (labeled gate + picks).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_080::ANGEL_PICK;
use crate::decision::prompt::catalog::bt9_080::BASE_PICK;
use crate::decision::prompt::catalog::bt9_080::MODE_PROMPT;

use crate::decision::prompt::catalog::bt9_080::MODE_ANGEL;
use crate::decision::prompt::catalog::bt9_080::MODE_BASE;

/// "purple or yellow Digimon card with 6000 DP or less" — the base trash-play pool.
fn purple_yellow_le6000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Purple)
            || d.printed_colors().contains(&Color::Yellow))
        && d.dp().matches(|dp| dp <= 6000)
}

/// "level 6 or lower Digimon card with [Angel] or [Fallen Angel] in its traits" — the ≤1-security pool.
fn angel_le6(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 6)
        && (crate::card_query::catalog::bt9_080::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt9_080::TRAIT_EXACT_2.matches(&d))
}

/// Mandatory pick of WHICH trash card matching `accept` to play for free; nothing if the pool is empty.
fn play_from_trash(ctx: &Ctx, accept: fn(LiveCard<'_>) -> bool, prompt: &PromptRef) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(accept))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&j) = ctx
        .for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 1, 1, prompt),
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((index, _)) = cands.get(j).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: p,
        zone: Zone::Trash,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let low_security = ctx.game.security_len(p) <= 1;
    let has_angel = ctx
        .game
        .trash(p)
        .iter()
        .any(|c| ctx.registry.get(c).is_some_and(angel_le6));
    // Q1873/Q1874: the Angel mode is OPTIONAL and only with ≤1 security. Offer the §15-9 choice only
    // when both the gate (≤1 security) holds AND an Angel candidate exists; otherwise just the base.
    if low_security && has_angel {
        let mode = ctx.pick_mode_prompt(&[&MODE_BASE, &MODE_ANGEL], &MODE_PROMPT)?;
        if mode == 1 {
            return play_from_trash(ctx, angel_le6, &ANGEL_PICK);
        }
    }
    play_from_trash(ctx, purple_yellow_le6000, &BASE_PICK)
}

pub static CARD: CardDef = CardDef {
    number: "BT9-080",
    name: "ラグエルモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    attribute: Attribute::Unknown,
    colors: &[Color::Purple, Color::Yellow],
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] You may DNA digivolve this Digimon and one of your other Digimon in play into a Digimon card in your hand for its DNA digivolve cost.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにコストを支払ってジョグレス進化できる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，耗費消耗值即可合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】可以支付费用，将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Play 1 purple or yellow Digimon card with 6000 DP or less from your trash without paying its memory cost. If you have 1 or fewer security cards, you may play 1 level 6 or lower Digimon card with [Angel] or [Fallen Angel] in its traits from your trash without paying its memory cost instead.",
                "【登場時】自分のトラッシュから、紫か黄のDP6000以下のデジモンカード1枚をコストを支払わずに登場させる。自分のセキュリティが1枚以下のとき、代わりに、特徴に「天使型」か「堕天使型」を持つLv.6以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】從我方廢卡區中，1張紫色或黃色DP值6000以下的數碼寶貝卡不需耗費消耗值即可登場。我方安全區有1張以下卡片時，則1張擁有「天使型」或「墮天使型」特徵的Lv.6以下數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】从我方的废弃区中，不支付费用登场1张DP不高于6000的紫色或黄色数码宝贝卡牌。当我方持有的安防卡牌不多于1张时，可以改为不支付费用登场1张拥有“天使型”或“堕天使型”特征且等级不高于Lv.6的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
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

    static PY5000: CardDef = CardDef {
        number: "T-PY5",
        name: "PurpleYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // ≤6000 → base pool
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PY8000: CardDef = CardDef {
        number: "T-PY8",
        name: "Bigpurplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000), // >6000 → NOT base pool
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static ANGEL6: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    // [On Play] with ≥2 security: only the base play (purple/yellow ≤6000), no mode choice.
    #[test]
    fn on_play_base_only_with_enough_security() {
        let reg = Registry::new(vec![&CARD, &PY5000, &ANGEL6, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["BT9-080".into()];
        g.players[0].trash = vec!["T-PY5".into(), "T-ANG".into()];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()]; // 2 security → no Angel option
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            assert!(
                !matches!(kind, DecisionKind::ChooseMode { .. }),
                "no mode choice with 2 security"
            );
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.iter().any(|c| c == "T-PY5")
                            && !options.iter().any(|c| c == "T-ANG")
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PY5")),
            "the purple ≤6000 Digimon was played from the trash"
        );
    }

    // [On Play] with ≤1 security: a mode choice — choosing the Angel mode plays the [Angel] Digimon.
    #[test]
    fn on_play_angel_mode_with_low_security() {
        let reg = Registry::new(vec![&CARD, &PY5000, &ANGEL6, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["BT9-080".into()];
        g.players[0].trash = vec!["T-PY5".into(), "T-ANG".into()];
        g.players[0].security = vec!["T-FILL".into()]; // 1 security → Angel option available
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_mode = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => {
                    saw_mode = true;
                    e.answer_choice(Answer::Number(1)) // choose the Angel mode
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_mode, "the mode choice was offered with ≤1 security");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ANG")),
            "the [Angel] Digimon was played from the trash"
        );
    }

    // effect[1] [End of Your Turn]: shared granted-DNA body offers a DNA digivolve using THIS
    // Digimon and another friendly Digimon.
    #[test]
    fn end_of_turn_offers_a_dna_digivolve() {
        static GREEN4: CardDef = CardDef {
            number: "T-G4",
            name: "Green4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static DNAMON: CardDef = CardDef {
            number: "T-DNA",
            name: "Dnamon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Purple),
                    level: Some(6),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Green),
                    level: Some(4),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREEN4, &DNAMON]);
        let mut g = base();
        g.memory = 0; // §6-6-4: turn end is postponed, so we can observe the result
        g.players[0].battle.push(inst(1, &["BT9-080"])); // Raguelmon itself is the top (host)
        g.players[0].battle.push(inst(2, &["T-G4"])); // the partner
        g.players[0].hand = vec!["T-DNA".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);

        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNA"))
            .expect("DNA-digivolved Dnamon on the field");
        assert!(dna.stack().iter().any(|c| c == "BT9-080"));
        assert!(dna.stack().iter().any(|c| c == "T-G4"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-DNA"));
    }

    // Q1873: with ≤1 security you may STILL play the base purple/yellow card (mode 0).
    #[test]
    fn on_play_base_mode_still_allowed_with_low_security() {
        let reg = Registry::new(vec![&CARD, &PY5000, &PY8000, &ANGEL6, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["BT9-080".into()];
        g.players[0].trash = vec!["T-PY5".into(), "T-ANG".into()];
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // base mode
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PY5")),
            "Q1873: the base purple play is still available with ≤1 security"
        );
    }
}
