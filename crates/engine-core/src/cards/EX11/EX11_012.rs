//! EX11-012 Medusamon（メデューサモン） — Digimon / Red / Lv.6 / DP 12000 / play cost 11 / Mega / Virus /
//!   [Dragonkin]/[LIBERATOR].
//! Digivolve: Red Lv.5: Cost 3.
//! [Effect]
//!   ＜Rush＞ ＜Progress＞
//!   [When Digivolving] [End of Attack] You may delete 1 of your opponent's Digimon with as much or
//!     less DP as this Digimon. Then, by returning 1 card from your opponent's trash to the bottom of
//!     the deck, they play 1 [Petrification] Token. (Digimon/White/3000 DP/[Your Turn] This Digimon
//!     can't suspend. [On Deletion] Trash your top security card.)
//!   [All Turns] When this Digimon would leave the battle area, by deleting 1 Token, it doesn't leave.
//! [Inherited] (none)   [Security] (none)
//!
//! References: Q5800, Q5801, Q6045, Q6514, §15-7, §15-7-4, §4-21.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_012::DELETE_PICK;
use crate::decision::prompt::catalog::ex11_012::LEAVE_DELETE_PICK;
use crate::decision::prompt::catalog::ex11_012::LEAVE_GATE;
use crate::decision::prompt::catalog::ex11_012::RETURN_COST_PICK;
use crate::decision::prompt::catalog::ex11_012::TOKEN_GATE;

/// `[When Digivolving]`/`[End of Attack]`: you may delete 1 opponent Digimon with DP ≤ this Digimon's;
/// then, by returning 1 card from the opponent's trash to their deck bottom, they play a token.
static WHEN_DIG_END_ATTACK_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(vec![]);
        };
        let mut ops: Vec<Op> = Vec::new();
        // (1) OPTIONAL "you may delete 1 opponent Digimon with DP ≤ this Digimon's" — labeled gate + pick.
        let my_dp = ctx.dp(&me);
        let targets = ctx.all_digimons(Filter::opponent_digimon().max_dp(my_dp));
        if !targets.is_empty()
            && let Some(iid) = ctx
                .pick_from_iids_prompt(targets, 0, 1, &DELETE_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::Delete { iid });
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TOKEN_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: true,
            accept: |_| true,
            count: CostCardCount::Exact(1),
            auto_all: true,
            prompt: &RETURN_COST_PICK,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::CreateToken {
                player: 1 - ctx.controller,
                token: "BT21-Petrification-Token".into(),
                count: 1,
            }]))
        }),
    }),
};

/// `[All Turns]` (`When::WouldLeave`): when THIS Digimon would leave, by deleting 1 of your Tokens,
/// prevent the leave. No "other than by your effects" carve-out.
static PREVENT_LEAVE_BY_TOKEN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // self-replacement only (the board sweep also dispatches here)
        }
        // "1 Token" — one of the controller's own battle-area Tokens (§4-21).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|i| {
                        top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| d.is_token())
                    })
                    .collect()
            },
            read: None,
            prompt: &LEAVE_DELETE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-012",
    name: "メデューサモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Rush, Property::Progress],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [End of Attack]",
                "【進化時】【アタック終了時】",
                "【進化時】【攻擊結束時】",
                "【进化时】【攻击结束时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [End of Attack] You may delete 1 of your opponent's Digimon with as much or less DP as this Digimon. Then, by returning 1 card from your opponent's trash to the bottom of the deck, they play 1 [Petrification] Token. (Digimon/White/3000 DP/[Your Turn] This Digimon can't suspend. [On Deletion] Trash your top security card.)",
                "【進化時】【アタック終了時】このデジモンのDP以下の相手のデジモン1体を消滅できる。その後、相手のトラッシュから、カード1枚をデッキの下に戻すことで、相手は「石化」（デジモン・白・DP3000・【自分のターン】このデジモンはレストできない。【消滅時】自分のセキュリティを上から1枚破棄する。）トークン1体を登場させる。",
                "【進化時】【攻擊結束時】可以消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。之後，從對方廢卡區中，將1張卡片放回卡組下面，對方使1隻「石化」（數碼寶貝・白・DP3000・【我方回合】此數碼寶貝無法休息。【消滅時】從我方安全區最上面廢除1張卡片。）的指示物登場。",
                "【进化时】【攻击结束时】可以消灭对方1只DP不高于此数码宝贝DP的数码宝贝。此后，可从对方的废弃区中，将1张卡牌放回到其卡组最下方，且对方登场1只“石化”（数码宝贝·白色·DP3000·【我方的回合】此数码宝贝无法转换为休息状态。【消灭时】丢弃我方安防区最上方的1张卡牌。）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, by deleting 1 Token, it doesn't leave.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、トークン1体を消滅させることで、離れない。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，消滅1隻指示物，即不會離開。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可消灭1只替代卡，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIG_END_ATTACK_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIG_END_ATTACK_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT_LEAVE_BY_TOKEN_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_LOW: CardDef = CardDef {
        number: "T-FL",
        name: "FoeLow",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_HIGH: CardDef = CardDef {
        number: "T-FH",
        name: "FoeHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000), // > Medusamon's 12000 → not a legal delete target
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillermon",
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

    /// The [Petrification] Token's real definition (shared with BT24-017).
    fn token_def() -> &'static CardDef {
        crate::cards::card("BT21-Petrification-Token").expect("token registered")
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &SRC5,
            &FOE_LOW,
            &FOE_HIGH,
            &FILLER,
            token_def(),
        ])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    /// Every top card on `p`'s field, in order — the cheapest way to say "what is on the board".
    fn tops(g: &Game, p: Pid) -> Vec<String> {
        g.players[p]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().cloned())
            .collect()
    }

    // [When Digivolving]: the ≤DP foe (5000) dies and the 15000 one does not; then a card leaves the
    // opponent's trash for their deck bottom and a [Petrification] Token enters their field.
    #[test]
    fn deletes_low_dp_then_opp_plays_token() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["EX11-012".into()];
        g.players[0].deck = vec!["T-FIL".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FL"])); // 5000 ≤ 12000 → deletable
        g.players[1].battle.push(inst(11, &["T-FH"])); // 15000 > 12000 → not a target
        g.players[1].trash = vec!["T-FIL".into()]; // one card to return (the token cost)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![10]),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // choose the original filler from the current trash
            ],
        );
        let c = e.committed();
        assert_eq!(
            tops(c, 1),
            vec!["T-FH".to_string(), "BT21-Petrification-Token".to_string()],
        );
        assert_eq!(
            c.players[1].deck,
            vec!["T-FIL".to_string()],
            "the returned card went to the opponent's deck bottom"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-FL".to_string()],
            "the selected filler returned; the freshly deleted foe remains"
        );
        assert_eq!(c.memory, 6 - 3);
    }

    // §15-7-4: the "by returning 1 card from your opponent's trash" cost is the controller's choice.
    // It is a MID-RUN yes/no, so declining ends only that clause — the delete from the first sentence
    // has already happened and stays.
    #[test]
    fn declining_the_token_cost_keeps_the_delete() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["EX11-012".into()];
        g.players[0].deck = vec!["T-FIL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FL"])); // 5000 ≤ 12000 → deletable
        g.players[1].trash = vec!["T-FIL".into()]; // a payable cost that is declined
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),     // delete gate
                Answer::Iids(vec![10]), // the delete target
                Answer::Bool(false),    // §15-7-4: decline the trash-return cost
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "the first sentence still deleted the 5000 DP foe and no Token replaced it: {:?}",
            tops(c, 1)
        );
        assert!(
            c.players[1].deck.is_empty(),
            "declined → nothing was returned to the opponent's deck bottom"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-FIL".to_string(), "T-FL".to_string()],
            "declined → the trash still holds the card the cost would have returned, plus the \
             freshly deleted foe"
        );
    }
    // The freshly deleted card makes an initially empty trash a payable cost.
    #[test]
    fn newly_deleted_card_can_pay_the_token_cost() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["EX11-012".into()];
        g.players[0].deck = vec!["T-FIL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![10]),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        assert_eq!(
            tops(e.committed(), 1),
            vec!["BT21-Petrification-Token".to_owned()]
        );
        assert_eq!(e.committed().players[1].deck, vec!["T-FL".to_owned()]);
        assert!(e.committed().players[1].trash.is_empty());
    }

    // [End of Attack]: the same body off the other timing.
    #[test]
    fn end_of_attack_deletes_and_plays_token() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5", "EX11-012"]));
        let mut victim = inst(10, &["T-FL"]);
        victim.suspended = true;
        g.players[1].battle.push(victim); // dies in the battle itself
        g.players[1].battle.push(inst(11, &["T-FL"])); // the effect's delete target
        g.players[1].trash = vec!["T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[
                Answer::Iids(vec![11]),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // choose the original filler from the current trash
            ],
        );
        let c = e.committed();
        assert_eq!(
            tops(c, 1),
            vec!["BT21-Petrification-Token".to_string()],
            "the battle killed one, the [End of Attack] delete the other, and a token replaced them"
        );
    }

    /// p0's Medusamon (iid 1) attacks a 15000 wall it cannot beat, with `token` deciding whether a
    /// Token of p0's is available to pay the would-leave prevention.
    fn attack_the_wall(token: bool, script: &[Answer]) -> Game {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-012"]));
        if token {
            g.players[0]
                .battle
                .push(inst(2, &["BT21-Petrification-Token"]));
        }
        g.players[0].security = vec!["T-FIL".into(), "T-FIL".into()];
        let mut wall = inst(10, &["T-FH"]);
        wall.suspended = true;
        g.players[1].battle.push(wall);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            script,
        );
        e.committed().clone()
    }

    // [All Turns]: deleting the Token keeps Medusamon on the board despite losing the battle.
    #[test]
    fn prevents_leave_by_deleting_token() {
        let c = attack_the_wall(
            true,
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        assert_eq!(
            tops(&c, 0),
            vec!["EX11-012".to_string()],
            "Medusamon stayed; the Token paid for it"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the Token's own [On Deletion] trashed its owner's top security"
        );
    }

    // No Token → nothing to pay with, so the leave happens.
    #[test]
    fn no_prevent_without_token() {
        let c = attack_the_wall(false, &[]);
        assert!(c.players[0].battle.is_empty());
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX11-012".to_string())
        );
    }

    // The box is self-keyed: another of your Digimon leaving must not consume the Token.
    #[test]
    fn ignores_other_instance_leave() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-012"]));
        g.players[0]
            .battle
            .push(inst(2, &["BT21-Petrification-Token"]));
        g.players[0].battle.push(inst(3, &["T-FIL"])); // 2000 — the one that dies
        g.players[0].security = vec!["T-FIL".into()];
        let mut wall = inst(10, &["T-FH"]);
        wall.suspended = true;
        g.players[1].battle.push(wall);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 3,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            tops(c, 0),
            vec![
                "EX11-012".to_string(),
                "BT21-Petrification-Token".to_string()
            ],
            "the Token was not offered for someone else's leave"
        );
        assert_eq!(c.players[0].security.len(), 1);
    }

    // §15-7-2 (Q5599): the Token meant to pay can't be deleted by effects, so the cost goes
    // unpaid and Medusamon loses the battle for real.
    #[test]
    fn an_undeletable_token_lets_medusamon_leave() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-012"]));
        let mut sac = inst(2, &["BT21-Petrification-Token"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[0].security = vec!["T-FIL".into(), "T-FIL".into()];
        let mut wall = inst(10, &["T-FH"]);
        wall.suspended = true;
        g.players[1].battle.push(wall);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. })),
            "no payment was attempted"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune Token survived — the cost went unpaid"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX11-012".to_string()),
            "§15-7-2: an unpaid cost buys no prevention — Medusamon was deleted"
        );
    }

    // Q5801: "they play 1 [Petrification] Token" is this effect playing one of the CONTROLLER's
    // cards, so a Crimson Blaze the controller cast — which bars only the OPPONENT from
    // effect-plays — leaves the token alone. The 15000-DP foe is out of the delete's reach, so the
    // digivolve resolves straight into the token half.
    #[test]
    fn a_lock_on_the_opponent_does_not_stop_the_token() {
        let reg = Registry::new(vec![
            &CARD,
            &SRC5,
            &FOE_HIGH,
            &FILLER,
            token_def(),
            crate::cards::card("BT8-097").expect("BT8-097 registered"),
        ]);
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Lv.5 red source, and the Option's red card
        g.players[0].hand = vec!["BT8-097".into(), "EX11-012".into()];
        g.players[0].deck = vec!["T-FIL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FH"])); // 15000 — survives Crimson Blaze
        g.players[1].trash = vec!["T-FIL".into()]; // the token's §15-7 cost
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(
            e.committed().cant_play_digimon_by_effect,
            Some(1),
            "Crimson Blaze locked the opponent, not the token's controller"
        );
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0])], // §15-7-4: accept the trash-return cost
        );
        assert!(
            tops(e.committed(), 1).contains(&"BT21-Petrification-Token".to_string()),
            "the token entered the locked opponent's field: {:?}",
            tops(e.committed(), 1)
        );
    }
}
