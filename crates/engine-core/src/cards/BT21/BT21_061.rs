//! BT21-061 MetalGreymon（メタルグレイモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Vaccine,
//! [Cyborg]/[ADVENTURE].
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Greymon] in name or w/[ADVENTURE]
//!           trait: Cost 3
//!         [On Play] [When Digivolving] To 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for every
//!           2 of your Tamers' colors.
//!         [Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of them
//!           have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn. Then, 1 of
//!           your Digimon may attack.
//! Inherited: ＜Alliance＞
//! Security: (none)
//!
//! Q&A: Q4568 — four Tamer colours yield ＜De-Digivolve 2＞.
//! Q4565 — the ＜Alliance＞ grant is mandatory once the effect activates.
//! Q4567/Q4731 — the following attack is optional even when the grant condition was unmet.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_061::DEDIGIVOLVE_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // "for every 2 of your Tamers' colors" — distinct colours across all the controller's Tamers.
    let colors = tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true);
    let count = (colors / 2) as u8;
    if count == 0 {
        return Ok(Outcome::Nothing); // ＜De-Digivolve 0＞ — nothing to do
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    // Q5628: N INDEPENDENT ＜De-Digivolve 1＞ activations — never one ＜De-Digivolve N＞ (§16-12:
    // separate instances are processed separately, with the target's state confirmed after each).
    Ok(Outcome::Sequence(
        (0..count)
            .map(|_| Op::DeDigivolve {
                iid: target.clone(),
                max: 1,
            })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-061",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Greymon] in name: Cost 3 (any colour).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[ADVENTURE] trait: Cost 3 (any colour).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["アドベンチャー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] To 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for every 2 of your Tamers' colors.",
                "【登場時】【進化時】相手のデジモン1体を自分のテイマーの色2色ごとに、≪退化1≫。",
                "【登場時】【進化時】我方馴獸師每有2種顏色，將對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】我方的驯兽师每有2种颜色，将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn. Then, 1 of your Digimon may attack.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが登場/進化したとき、そのデジモンが特徴に「アドベンチャー」を持つなら、ターン終了まで、自分のデジモン1体は≪連携≫を得る。その後、自分のデジモン1体でアタックできる。",
                "【我方回合】［每回合1次］我方其他數碼寶貝登場/進化時，若該數碼寶貝擁有「大冒險」特徵，在回合結束前，我方1隻數碼寶貝獲得《聯手》。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝登场/进化时，若该数码宝贝拥有“大冒险”特征，则直到回合结束为止，我方的1只数码宝贝获得《联协》效果。此后，可以用我方的1只数码宝贝进行攻击。",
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
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    adventure_ally_alliance_then_attack(
                        ctx,
                        &crate::card_query::catalog::bt21_061::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    persistent: &[INHERITED_ALLIANCE],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static TAMER_RY: CardDef = CardDef {
        number: "T-TRY",
        name: "Redyellowtam",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_GB: CardDef = CardDef {
        number: "T-TGB",
        name: "Greenblacktam",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.5 foe with two under-cards (so ＜De-Digivolve＞ can peel).
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &TAMER_RY, &TAMER_GB, &FOE5, &FOE4, &FOE3])
    }

    #[test]
    fn digivolve_lines_and_alliance() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert_eq!(CARD.digivolve[1].name, Some("グレイモン"));
        assert_eq!(CARD.digivolve[2].traits, &["アドベンチャー"]);
        assert!(CARD.digivolve.iter().all(|r| r.cost == 3));
    }

    // [On Play]: 4 distinct Tamer colours (Red/Yellow + Green/Black) → ⌊4/2⌋ = ＜De-Digivolve 2＞.
    #[test]
    fn on_play_dedigivolves_by_half_tamer_colors() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-TRY"]));
        g.players[0].battle.push(inst(2, &["T-TGB"]));
        g.players[0].hand = vec!["BT21-061".into()];
        // Opponent Lv.5 over two under-cards → De-Digivolve 2 peels to the Lv.3 base.
        g.players[1]
            .battle
            .push(inst(10, &["T-F3", "T-F4", "T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            foe.stack(),
            vec!["T-F3".to_string()],
            "＜De-Digivolve 2＞ peeled to the Lv.3"
        );
    }

    // [When Digivolving]: 2 distinct Tamer colours (Red/Yellow) → ⌊2/2⌋ = ＜De-Digivolve 1＞ (separate
    // effect slot from [On Play]'s identical body).
    #[test]
    fn when_digivolving_dedigivolves_by_half_tamer_colors() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &TAMER_RY, &FOE4, &FOE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].battle.push(inst(2, &["T-TRY"]));
        g.players[0].hand = vec!["BT21-061".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 digivolve draw
        // Opponent Lv.4 over 1 under-card → De-Digivolve 1 peels to the Lv.3 base.
        g.players[1].battle.push(inst(10, &["T-F3", "T-F4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            foe.stack(),
            vec!["T-F3".to_string()],
            "＜De-Digivolve 1＞ peeled to the Lv.3 on digivolve"
        );
    }

    // effect[2] `[Your Turn][OPT]` shared M4 box: playing an [ADVENTURE] Digimon grants it ＜Alliance＞
    // then optionally forces an attacker to attack (BT21-061's own listener).
    #[test]
    fn shared_box_alliance_then_force_attack() {
        static ADV3: CardDef = CardDef {
            number: "T-ADV3B",
            name: "Advmon61",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            traits: &[crate::TypeTrait::ADVENTURE],
            ..CardDef::EMPTY
        };
        static FOEB: CardDef = CardDef {
            number: "T-FOEB",
            name: "Foemon61",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ADV3, &FOEB]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["BT21-061"])]; // the listener; may attack
        g.players[0].hand = vec!["T-ADV3B".into()];
        g.players[1].battle = vec![{
            let mut i = inst(9, &["T-FOEB"]);
            i.suspended = true; // a suspended attack target
            i
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&50) => {
                    e.answer_choice(Answer::Iids(vec![50])) // grant ＜Alliance＞ to the played Digimon
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the attacker pick
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // → Digimon target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 50, Property::Alliance),
            "the played [ADVENTURE] Digimon gained ＜Alliance＞ for the turn"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the forced attack deleted the 3000-DP target"
        );
    }

    // No Tamers → 0 colours → ＜De-Digivolve 0＞ → no pick offered, opponent untouched.
    #[test]
    fn no_tamers_no_dedigivolve() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-061".into()];
        g.players[1].battle.push(inst(10, &["T-F4", "T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            foe.stack().len(),
            2,
            "no Tamer colours → no ＜De-Digivolve＞"
        );
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Alliance);
    }
}
