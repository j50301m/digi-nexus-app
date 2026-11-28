//! EX11-041 Oblivimon（オブリビモン） — Digimon / Black·Blue / Lv.5 (Ultimate) / DP 7000 / play 7 / Ultimate / Virus /
//!   [Cyborg]/[LIBERATOR].
//! Number: EX11-041 · Name: Oblivimon · Card Type: Digimon · Colours: Black·Blue · Form: Ultimate ·
//!   DP: 7000 · Cost: 7 · Attribute: Virus · Traits: [Cyborg]/[LIBERATOR].
//! Digivolve: Black·Blue Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Cyborg]/[Machine] trait: Cost 3.
//! [Effect]
//!   {Security} [End of Opponent's Turn] Play this card without paying the cost.
//!   [On Play] [When Digivolving] Flip your opponent's top face-down security card face up and
//!     ＜De-Digivolve 1＞ 1 of their Digimon. Then, if it's their turn, this Digimon may digivolve into
//!     [Invisimon] in the hand without paying the cost.
//!   [Your Turn] When any of your Digimon check face-up security cards, you may place this Digimon's top
//!     stacked card face up as the bottom security card.
//! [Inherited]
//!   [Your Turn] This Digimon's attack target can't change.
//! [Security] (none)
//! Q&A:
//!   Q5867 — if the opponent's TOP security card is ALREADY face up, the [On Play][When Digivolving]
//!     flip flips the 2nd-from-top (the topmost still-face-DOWN card).
//!   Q5868/Q5869/Q5870/Q5871 govern face-up security cards generally (they stay revealed; checks and
//!     [Security] effects still apply; a shuffle re-hides them).
//!   Q5872 — [Security]-effect ordering on a simultaneous check ([Security] first, then turn-player triggers).
//!   Q5873 — after this [Your Turn] box places its top card at the security bottom during an attack's
//!     face-up check, the under-card's [End of Attack] still triggers.
//!   Q5874 — playing this from {Security} at end of opponent turn can empty the security stack and lose
//!     the game (§6).

use crate::card_query::catalog::ex11_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_041::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex11_041::EVO_CARD;
use crate::decision::prompt::catalog::ex11_041::PLACE_GATE;

/// `{Security} [End of Opponent's Turn]` (G-A): play THIS security card to its owner's field for free.
fn security_eot_play(ctx: &Ctx) -> RunResult {
    let Some((player, index)) = ctx.security_slot() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaySecurityCardSelf {
        player,
        index,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: flip opp top face-down sec face up + ＜De-Digivolve 1＞ 1 opp
/// Digimon; then, if it's THEIR turn, may free-digivolve SELF into a hand [Invisimon].
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "Flip your opponent's top face-down security card face up" — always (Q5867).
    ops.push(Op::FlipSecurityFaceUp { player: opp });
    // "and ＜De-Digivolve 1＞ 1 of their Digimon" — mandatory when a target exists.
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 1,
        });
    }
    let me = ctx.self_iid.clone();
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        let mut ops = Vec::new();
        if let Some(me) = me
            && ctx.game.turn() != ctx.controller
        {
            // §16-26 free-digivolve targets: distinct hand [Invisimon] whose printed lines accept SELF.
            let mut cards: Vec<usize> = Vec::new();
            {
                for (hand_index, card) in ctx.game.own_hand().iter().enumerate() {
                    let ok = ctx.registry.get(card).is_some_and(|d| {
                        d.printed_card_type() == CardType::Digimon
                            && query::NAME_EXACT_1.matches(&d)
                    });
                    if ok && ctx.blast_digivolve_sources(card).contains(&me) {
                        cards.push(hand_index);
                    }
                }
            }
            if !cards.is_empty()
                && let Some(&i) = ctx
                    .pick_from_cards_prompt(
                        cards
                            .iter()
                            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                            .collect(),
                        0,
                        1,
                        &EVO_CARD,
                    )?
                    .first()
                && let Some(into) = cards.get(i)
            {
                ops.push(Op::BlastDigivolve {
                    target: me,
                    hand_index: *into,
                    payment: Payment::WithoutPaying,
                });
            }
        }
        Ok(ops_or_nothing(ops))
    }))
}

/// `[Your Turn]` N6 board reactor: when your Digimon check face-up security, MAY place THIS Digimon's
/// top stacked card (itself) face up as the bottom security card.
fn when_check_face_up_security(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&PLACE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
        iid: me,
        top: false, // place at the BOTTOM of the security stack
        face_up: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-041",
    name: "オブリビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Black, Blue]).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Cyborg]/[Machine] trait: Cost 3 — two OR lines.
        DigivolveReq {
            level: Some(4),
            traits: &["サイボーグ型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            traits: &["マシーン型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Flip your opponent's top face-down security card face up and ＜De-Digivolve 1＞ 1 of their Digimon. Then, if it's their turn, this Digimon may digivolve into [Invisimon] in the hand without paying the cost.",
                "【登場時】【進化時】相手の裏向きのセキュリティを上から1枚表向きにし、相手のデジモン1体を≪退化1≫。その後、相手のターンなら、このデジモンを手札の「インビジモン」にコストを支払わずに進化できる。",
                "【登場時】【進化時】從對方背面朝上的安全區最上面將1張卡片翻成正面朝上、將對方1隻數碼寶貝《退化1》。之後，若是對方回合，此數碼寶貝不需耗費消耗值即可進化成手牌中的「隱形獸」。",
                "【登场时】【进化时】将对方安防区最上方1张正面朝下的卡牌变为正面朝上，并将对方的1只数码宝贝《退化1》。此后，若在对方的回合中，则可以不支付费用将此数码宝贝进化成手牌中的“隐形突袭兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon check face-up security cards, you may place this Digimon's top stacked card face up as the bottom security card.",
                "【自分のターン】自分のデジモンが表向きのセキュリティをチェックしたとき、このデジモンに重ねられているカードを上から1枚セキュリティの下に表向きで置ける。",
                "【我方回合】我方數碼寶貝確認正面朝上的安全區卡片時，可將疊放在此數碼寶貝最上面的1張卡片正面朝上放置在安全區下面。",
                "【我方的回合】当我方数码宝贝判定正面朝上的安防卡牌时，可以将重叠在此数码宝贝最上方的1张卡牌正面朝上置于安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Security} [End of Opponent’s Turn]",
                "{セキュリティ}【相手のターン終了時】",
                "｛安全區｝【對方回合結束時】",
                "{安防}【对方的回合结束时】",
            )),
            text: PromptText::new(
                "{Security} [End of Opponent’s Turn] Play this card without paying the cost.",
                "{セキュリティ}【相手のターン終了時】このカードをコストを支払わずに登場させる。",
                "｛安全區｝【對方回合結束時】這張卡片不需耗費消耗值即可登場。",
                "{安防}【对方的回合结束时】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_eot_play(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenYouCheckFaceUpSecurity,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_check_face_up_security(ctx),
            },
        ),
    ],
    // The printed `[Inherited] [Your Turn] This Digimon's attack target can't change`
    // box, in the one shared spelling (§11-2-7-2/3, Q6081 — bars EVERY switch, not just a block).
    persistent: &[INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK4: CardDef = CardDef {
        number: "T-B4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.6 Invisimon (Black·Blue) whose digivolve line accepts a Lv.5+ Black·Blue source.
    static INVISIMON: CardDef = CardDef {
        number: "T-INVIS",
        name: "インビジモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    #[test]
    fn dual_colour_two_lines_plus_two_trait_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND-colour line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["サイボーグ型"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["マシーン型"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.traits.len() <= 1),
            "no AND-trait line"
        );
    }

    // [On Play] on YOUR turn: flip opp top face-down sec + ＜De-Digivolve 1＞; the free-into-[Invisimon]
    // clause is SKIPPED (it's not their turn).
    #[test]
    fn on_play_flips_and_dedigivolves_no_evo_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &BLACK4, &INVISIMON, &OPP, &OPP_TOP, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-B4"])); // black Lv.4 source
        g.players[0].hand = vec!["EX11-041".into(), "T-INVIS".into()];
        g.players[0].deck = vec!["T-B4".into(); 3];
        // Opponent: an over-stacked Digimon → ＜De-Digivolve 1＞ trims it; a face-down security to flip.
        g.players[1].battle.push(inst(10, &["T-OPP", "T-OPPT"]));
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].security.first().is_some_and(|s| s.faceup),
            "the opponent's top face-down security is now face up"
        );
        let opp10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("iid 10 alive");
        assert_eq!(
            opp10.stack(),
            vec!["T-OPP".to_string()],
            "＜De-Digivolve 1＞ peeled 1 card"
        );
        // On YOUR turn the free-into-[Invisimon] clause never fires: Oblivimon stays the top.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-041")),
            "no free digivolve into Invisimon on your own turn"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-INVIS".to_string()),
            "Invisimon stays in hand"
        );
    }

    // {Security} [End of Opponent's Turn]: Oblivimon plays itself from its OWNER's security for free at
    // the opponent's turn-end; the [On Play] then fires on THEIR turn, so it may free-digivolve into a
    // hand [Invisimon].
    #[test]
    fn security_eot_self_play_then_free_into_invisimon() {
        let reg = Registry::new(vec![&CARD, &INVISIMON, &SEC]);
        let mut g = base();
        g.turn = 1; // the OPPONENT (p1) is the turn player → p0's "opponent's turn"
        g.memory = -3; // on p1's side; Pass flips it and ends p1's turn
        g.players[0].security = vec![SecCard::up("EX11-041".into())];
        g.players[0].hand = vec!["T-INVIS".into()]; // an in-hand Invisimon to free-digivolve into
        g.players[0].deck = vec!["T-SEC".into(); 5];
        g.players[1].deck = vec!["T-SEC".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "Oblivimon left p0's security"
        );
        // Oblivimon played itself, then (their turn) free-digivolved into Invisimon.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-INVIS")
                    && i.stack().iter().any(|x| x == "EX11-041")),
            "Oblivimon free-digivolved into Invisimon at the opponent's turn-end, board = {:?}",
            c.players[0]
                .battle
                .iter()
                .map(|i| i.stack())
                .collect::<Vec<_>>()
        );
    }

    // N6 board reactor: when Oblivimon (attacking) checks a FACE-UP security card, you may place its own
    // top card face up at the security bottom.
    #[test]
    fn n6_places_self_on_security_bottom_on_face_up_check() {
        static OWN: CardDef = CardDef {
            number: "T-OWN",
            name: "Ownmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN, &SEC]);
        let mut g = base();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-OWN", "EX11-041"])); // OWN under, Oblivimon top
        g.players[1].security = vec![SecCard::up("T-SEC".into())]; // face-up → a face-up check
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Oblivimon's top card was placed onto its owner's security"
        );
        assert!(
            c.players[0]
                .security
                .first()
                .is_some_and(|s| s.faceup && s.card == "EX11-041"),
            "Oblivimon placed face up at the BOTTOM of its own security"
        );
    }

    // inherited [Your Turn] attack-target lock, active only on the controller's turn.
    #[test]
    fn inherited_attack_target_lock_only_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-041", "T-TOP"])); // Oblivimon as a digivolution card
        g.turn = 0;
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "[Your Turn] the §11-2-7-2/3 attack-target lock is live"
        );
        g.turn = 1;
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "inactive on the opponent's turn"
        );
    }
}
