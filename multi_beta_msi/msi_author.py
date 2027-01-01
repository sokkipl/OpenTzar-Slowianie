"""Standard per-user WiX MSI authoring from an independently security-approved payload.
No installation, download, signing, release, or executable invocation is performed here.
"""
import argparse, hashlib, json, pathlib, re, uuid, xml.etree.ElementTree as ET
W = "http://wixtoolset.org/schemas/v4/wxs"
U = "http://wixtoolset.org/schemas/v4/wxs/ui"
ET.register_namespace("", W); ET.register_namespace("ui", U)
NS = uuid.UUID("ccbc66b9-7ea4-48b0-87ca-24723438d594")
HEX = re.compile(r"[0-9a-f]{64}")
FORBIDDEN_NAMES = {"server.exe","verify13.exe","accounts11.json","smoke-accounts.json","known_hosts","ready.json","source13.txt"}
FORBIDDEN_EXT = {".pem",".key",".pfx",".p12",".snk",".wdt",".wdk",".cmd",".bat",".ps1",".vbs",".scr",".msi",".py"}
DEVICES = {"CON","PRN","AUX","NUL",*(f"COM{i}" for i in range(1,10)),*(f"LPT{i}" for i in range(1,10))}
# Exact data-only runtime inventory from pinned WMP-1.7.28 ZIP
# (SHA256 72bfb8ae5dba06f3a5c75be329af92d072fa24f36bc4b337f8d484ec77d13b63).
# The historical game layout names these resource directories 'src'; no code,
# script, key, server binary, or unlisted payload is admitted by this exception.
PINNED_RUNTIME_DATA = {
    "Game/src/art/army/eye.png": "eb0df714c11617525bf3df89d000dce7fc3e33c2f7ce5373d618694147ec1b9e",
    "Game/src/art/army/heavy.png": "0cde9b17787aef466af148cdccb729f011acd76a171d970900d3f2187c38a127",
    "Game/src/art/army/heavyhorse.png": "e7d302aeb39406fbd4c96b0c7bdd75d568e5dfd4eec507b6e4ff48684b5bed40",
    "Game/src/art/army/heavyhorse_attack.rle": "8b7de183d70e2934782657fd125c26aa9bbea3a69f95b964099ba11c8f3900b7",
    "Game/src/art/army/heavyhorse_attack_s.rle": "c2144deee1bc37645f2ea7abd444273235771c18ec1fbcd97acb42f64b6a3846",
    "Game/src/art/army/heavyhorse_die.rle": "6ab0193f033f13260457272434fa6e42c054086d7c8df448dd923731459a4b4d",
    "Game/src/art/army/heavyhorse_die_s.rle": "8b03e4d19a1e230d5a1abd4e0c01f29fe986ce6eb39256c40842737eaa2862c7",
    "Game/src/art/army/heavyhorse_idle.rle": "377df8773513000e04d5c774e0d57d15f93608c95a3fef547392fc6eea32196d",
    "Game/src/art/army/heavyhorse_idle_s.rle": "67579dac1a1e363540d13b7affd5b5ef2e6f37c017e2babef3061b2349d4b626",
    "Game/src/art/army/heavyhorse_walk.rle": "9bfc864708aed8c80e414a3c141753d97ccf45c608066953685542af4ad1d011",
    "Game/src/art/army/heavyhorse_walk_s.rle": "7a8a54c679e28946951626c63a6b23c82fe3ffd059b68b7192293b8ed2b7d14e",
    "Game/src/art/army/javelin.png": "bdd5399214899aa115dcd2f3de392b1ee07c8d2159b9de082093f6dab78bb50e",
    "Game/src/art/army/javelin_attack.rle": "a4d6ddca2778817ed7f3e491c518e74bea1edb879cf09f39dde73012024d2288",
    "Game/src/art/army/javelin_attack_s.rle": "b06622517b78d07e29827f5424e4f9ed56975e9a24fc48a1af8c80b26080edbc",
    "Game/src/art/army/javelin_die.rle": "1b5e5369b95583b1517d649033cefb1bd0c366ea9824cf0267b9b46d5c227a57",
    "Game/src/art/army/javelin_die_s.rle": "4e76c6a59ea40291cfd843fe30e0b54724a33d91133bce39a44efce6ab5a702c",
    "Game/src/art/army/javelin_idle.rle": "d10743a502abc8e326b94c00c1d696fd22fed3919220eedb734b6747730837fc",
    "Game/src/art/army/javelin_idle_s.rle": "9e0ce2be84aa883270ae55d349313aae916d692eb425864dbba9be32b6dce848",
    "Game/src/art/army/javelin_projectile.rle": "7f0f9aadde7097155553ca9464b1b5cec7fe0c9ef7676597db368515e1aa5877",
    "Game/src/art/army/javelin_walk.rle": "ff3f72de96385d6d8ac1075addf70c1d66be4b29d1c95b1ff0d5f4b3060e087a",
    "Game/src/art/army/javelin_walk_s.rle": "59d56401190048ae50b29dd5c8c462c849509ff9c8fdb76c71a35929b93fe0d9",
    "Game/src/art/army/lancer.png": "5f91dc6b106ef9061f0e0323e19709188bff59bac88ceb65678e2d4641a16c20",
    "Game/src/art/army/lancer_attack.rle": "4b634256655534ee657998ff69e2796fca6465bcc390b4b690b9e7c7b3c042f8",
    "Game/src/art/army/lancer_attack_s.rle": "7ec852f35572b5546cc05aa790160e399bdbbca2c80b78dad55dd7935c7e7aaf",
    "Game/src/art/army/lancer_die.rle": "e5e4e783e5758dccbc9c3f8e2e9dc615ee9e2eec1c390c8a4fa989fadd79dc19",
    "Game/src/art/army/lancer_die_s.rle": "5579508687fbb546801b3cb09f92289d60270ddeafd76e80c5e605b170294389",
    "Game/src/art/army/lancer_idle.rle": "feda91185691e5faf4b6d9a3768c021e0c430187f980effa83bc31d1816f4546",
    "Game/src/art/army/lancer_idle_s.rle": "51f9c6d767f6d7b99ddda39fbd3138f92e6c34788cc177cbf4ad9c1cefdc5c4e",
    "Game/src/art/army/lancer_walk.rle": "5000edb5a1e3b914311fcb7fb84390a6ba254be79dc57de3a6858c4538a7c1ee",
    "Game/src/art/army/lancer_walk_s.rle": "9eb8452008defc82af39aeb4c8152d2fdc20598ce00aaace25535536d200fffc",
    "Game/src/art/army/lances.png": "186d00d89950a6d0d3193e1df4c822aa641198600e2942927dd151f6f60a8682",
    "Game/src/art/army/retainer.png": "d55a2ad2729575ba5cf07f01466adcfe3c441c4b967e040b44eb7385d4874eec",
    "Game/src/art/army/retainer_attack.rle": "aa30a377392007dd8cef242cf25720b2ccd8201d34f932927ed65690c77d3319",
    "Game/src/art/army/retainer_attack_s.rle": "fe80d6e9c1921d0abcd473d78ecd40d2e94af518ecc09989f5b9198393e084ea",
    "Game/src/art/army/retainer_die.rle": "2c4ea0a03a8145eca9df2e123e9c9fb73b9d46b64a0e6e578401cc30ef6b800b",
    "Game/src/art/army/retainer_die_s.rle": "faa71ffaafd6197971f5a505b0184344510802c7d77201482b92832f327ed847",
    "Game/src/art/army/retainer_idle.rle": "12116ac7f8df0405eedd640ef3e642a2f8f9a6113216c0daaf8abe2f673ec197",
    "Game/src/art/army/retainer_idle_s.rle": "2bd00509fb3f12915712e2a93231f0c618f6ee2f3fd6812f76f336cae9b33708",
    "Game/src/art/army/retainer_walk.rle": "a51071d2a69d1073893db43305220a614038023a8aeb27cded22399bb3f167f6",
    "Game/src/art/army/retainer_walk_s.rle": "980b402ce6c11229e8603b4389e287ecb084c099cca6eb25d25ce96808439a20",
    "Game/src/art/army/retinue.png": "945ee58b24feb238cd667396dec6ee013085d3f0f5ddc586f08bf2e74742a890",
    "Game/src/art/army/rider.png": "6f7908d46c45ae55484594872b5b99cb4ecfc37a75981a0e77e6c2db92f5e681",
    "Game/src/art/army/rider_attack.rle": "f32ecc30e5c4781da265a9a06e87981823f56bb69aab366934c4b4d75a159326",
    "Game/src/art/army/rider_attack_s.rle": "5e6f8f85ab53bc78bc073b3185f508c6dc39792b8932fd1d4b84bf9bd01adfa4",
    "Game/src/art/army/rider_die.rle": "a176227ddde70dd5bde6fc4cef384758d9f9a81c7505bf1a04149daa8dedeb4d",
    "Game/src/art/army/rider_die_s.rle": "a38e84de92fe9203e43a9b759721891f1924244cf5a5b1444422c6329602a00b",
    "Game/src/art/army/rider_idle.rle": "3e2b16df7bd94092a4b84505845c55e1a058a0a26749ad17eb87c55bdb9799ae",
    "Game/src/art/army/rider_idle_s.rle": "b0619480885c7cf80a25e1b4b3d01db2825033922ebe16d3346306413a333798",
    "Game/src/art/army/rider_walk.rle": "75a7b4570d0908de2176784fa4ae6b82eeca909a77861a476b09a098dba0efdc",
    "Game/src/art/army/rider_walk_s.rle": "5e6f8f85ab53bc78bc073b3185f508c6dc39792b8932fd1d4b84bf9bd01adfa4",
    "Game/src/art/army/scouting.png": "c28e6e2f67d758f2c1b4e3bee7e34fbb7aa23d13966e809c2b68efb9ce1b89ce",
    "Game/src/art/army/shieldman.png": "4461cd7f3a87ed5251aeaa9fcd3568fe834321701d6e6e65500bf3f6ff215cd6",
    "Game/src/art/army/shieldman_attack.rle": "0f04e002fd5c246a4edbf2fd667f11926e9d46f7bc1161c98aed8df912de806e",
    "Game/src/art/army/shieldman_attack_s.rle": "d40a1fac52afb64bb8c07f298c52afb85cac181c86bb66172366319cb19f4bee",
    "Game/src/art/army/shieldman_die.rle": "e4428330f2d27d7949931f42f9813161b234f391a2812cf9b5e9cbd98a8fcb69",
    "Game/src/art/army/shieldman_die_s.rle": "11c574e7d54da4172e114b321b6cf09ff4d9778b5b3d8502ec7ef574627e5f3f",
    "Game/src/art/army/shieldman_idle.rle": "b056825619e1a364966b2ed1b4c9bdb01f7e9a778d1876e49fd7e208519ea311",
    "Game/src/art/army/shieldman_idle_s.rle": "1280caac5ca50fa245fb175a0d445387bf0e7a4195b77324ee1b81251e2ddd78",
    "Game/src/art/army/shieldman_walk.rle": "595117e2b929acb0cc2d50af4d5dd89c72e1d2b6d5de5302e278f0c4c40e447e",
    "Game/src/art/army/shieldman_walk_s.rle": "6fffa47fb2a4d9bc822975ddcb14253223821d6373343604e7c93ca1fbc8e72a",
    "Game/src/art/army/slinger.png": "a8ff79e4ab8f4b9131ab09fbe471e262ea71209b1225893d6d5096f3966950a6",
    "Game/src/art/army/slinger_attack.rle": "ef1f78c41244477b22e43e684437846520a5e71426480ab6c5e035be08af4bf5",
    "Game/src/art/army/slinger_attack_s.rle": "d22cdc0e485aa13ae21fc4fe6707386c58161c3320c260e3fd58a12be576a370",
    "Game/src/art/army/slinger_die.rle": "5a41c56547e32902280308d8ec571c812cf091dd5a7ea6129afed04305d9d4e0",
    "Game/src/art/army/slinger_die_s.rle": "b14dd7f4aad57a5bc3c116c850568ef5e4f6314aef67426a7bdcc654f2fa4019",
    "Game/src/art/army/slinger_idle.rle": "cfcb8774de99d1b1f5ba40b597e43324dffe4a6ef134e7524a31115c773c320b",
    "Game/src/art/army/slinger_idle_s.rle": "3e361b3c2ae28852ca54fe16a54579d447b4aa7e2b786af3f64fd498ff83080f",
    "Game/src/art/army/slinger_walk.rle": "b709c5c254555b93ae5e9151cede5694b77df52adce467b39c4801575d3c99c1",
    "Game/src/art/army/slinger_walk_s.rle": "cbdf8a3c159209b5625078f67684acfb1fa71c755d8156150a023cce4a3c10d1",
    "Game/src/art/army/throwing.png": "54b6189e693eed7daa246f8a3dba3451e811b42903af3b7c365a4a1478ea4131",
    "Game/src/art/army/tips.png": "af48ba8285df0111f0f50fa0da5033a86ecba7ebad9857757966d8cce44bd102",
    "Game/src/art/army/tribal.png": "a3797ab137093a7820735b38509ae6000f67d35a50b9819a79b2fe2cc2797ad9",
    "Game/src/art/army/tribal_attack.rle": "823ab496a2cb438caa1d25057a993bb0ef6c886af1c7d9c69709cb58a5529f37",
    "Game/src/art/army/tribal_attack_s.rle": "6a03e69fa7dc2fda07d65edeb82f2336a1b6f2706fd00523b845e5eab9272529",
    "Game/src/art/army/tribal_die.rle": "3568136336c67b5907f3ed85bf228900e3d8b5fbe3fd8b9073e59d9c1c9ca51d",
    "Game/src/art/army/tribal_die_s.rle": "d639ad5537ff04d5168efdb2e978030b632b97661d3c45154e9a6d9fa617446a",
    "Game/src/art/army/tribal_idle.rle": "218b82924929cf3f9a2b259afec4d1e32b772e63dc084fcf2a34d52238ebba2f",
    "Game/src/art/army/tribal_idle_s.rle": "d2b01afb5257f7f75cd67e2a6434c2cc47a82ecfaaa0bb087e70b6d6635a5805",
    "Game/src/art/army/tribal_walk.rle": "7a980234da9bfef24f10988f289d413391d6aad51fcf73df3487ffb38cdc0fe4",
    "Game/src/art/army/tribal_walk_s.rle": "76998eea0d01b967c9bb0e0f9bdb14e6afdb8832a5bfacde2e1add55d1af3f92",
    "Game/src/art/army/watcher.png": "03a36a35a59cab0fa14f57545a8b28b766e3ca676a51c23c55077d9561641be6",
    "Game/src/art/army/watcher_attack.rle": "7846e594545b89baadf0f565194acfd2f43026acb687ae22b5962971c083f22a",
    "Game/src/art/army/watcher_attack_s.rle": "c8d4a35f8dd0a9985342f3931b08246c4501632e2d13286a281aa09682760c76",
    "Game/src/art/army/watcher_die.rle": "c34403a66ade67b7dc0e885f0f0b390d1ad917917c3ff87bc2efe03516104c24",
    "Game/src/art/army/watcher_die_s.rle": "1e1cda196d0e93935d1e3b02ee4495ce713e7062efc2235b941f1b710a3d49b3",
    "Game/src/art/army/watcher_idle.rle": "2dfbd86e6d7133985df8c87a11f1f86eb3d584dbf7a3fc27eb1be0dd36cd2732",
    "Game/src/art/army/watcher_idle_s.rle": "d3bc082e5eac0844d13e6043508e5c91442b36823696a6cc2f8f1867a5ebd8d6",
    "Game/src/art/army/watcher_walk.rle": "f94093c38530fe00b672644dd98db84ab22245d855b81cbdc268f44f8e6ffd00",
    "Game/src/art/army/watcher_walk_s.rle": "63e1e9e0e01423bbc89f33315396e62f68bf18b758074590c4f62c9e5bdc2cda",
    "Game/src/art/chram/drumstick.png": "14da97db292b5c69305925210dc028b4a3d26ce97131b28c8e11ee463dbe9e23",
    "Game/src/art/chram/grove_retro.rle": "92e2e0d7f675b8ece332768c27f10d3637409962567765b849ed8696c3475bdb",
    "Game/src/art/chram/icon_boar.png": "349d958c13506409b0d990ab052cbe15232eba5e05235a5c321752b05dbcbec9",
    "Game/src/art/chram/icon_egg.png": "4af21b09490bcffcfba4e1f49421221c209cd4f69fe408e08a4fb8d715560adc",
    "Game/src/art/chram/icon_grove.png": "6dc73afbf0c82e1532744b7f20850a73bb93fb06aa11b32f930de6956ab64d4b",
    "Game/src/art/chram/icon_idol.png": "76d01c42c0ff005a8115be6511109202ffbe71df744b7bfc2cae05bfc2a7dadf",
    "Game/src/art/chram/icon_leszy.png": "5445d2b539bba56f1db425e1256f73ac95d9f2a2ab20b9afb6d08b407e2e88a0",
    "Game/src/art/chram/icon_mage.png": "f7435e185ad2c1217e13fc4485adb14c2509551df98244ceb28a17b4ff23e448",
    "Game/src/art/chram/icon_mist.png": "de106c8de0eeb06c2acb7cd938abe2da6c9be203a29f3f6fcb12e5f4dee0d936",
    "Game/src/art/chram/icon_perun.png": "69876e86b2c756d812cc893c4a36824a2bb80590686deff37af686d84bdd6a66",
    "Game/src/art/chram/icon_priest.png": "092c6572a740add94fb0cb9562064d7c134c645d2ac66b941b622d35edc8679b",
    "Game/src/art/chram/icon_raven.png": "19618ea195fdc15507a42e8fa9de8d479cd498244784a11689b10ad68a434941",
    "Game/src/art/chram/icon_reaction.png": "8912d831fe678e0b1327c7640c25e45c583b6159dc3cd390e58ef4804e0b6838",
    "Game/src/art/chram/icon_roots.png": "144316af45d1faae2b2b43b5843361ca1d13cf098cad11a1c38ea8ee779812c7",
    "Game/src/art/chram/icon_wolf.png": "6264ec4b0a64383997bc17240d87ef7b251a79ee7ee7a9400f2ec77d62581d34",
    "Game/src/art/chram/mist_cycle.png": "e9e56a766b450f15c75806dfb7fbff4b2ea4f95806cb5411c4b53e8d8e22ad51",
    "Game/src/art/chram/motion/boar_attack.rle": "d0cf2b8153deec5a3899b8c7de69106c9377517fa2b2de8fc011b0ee15a74460",
    "Game/src/art/chram/motion/boar_attack_s.rle": "19977521db6a0117386d713e18aa25014f6d822e5168388737e5916dc6b7fe54",
    "Game/src/art/chram/motion/boar_die.rle": "443f68b3af777101626d2fdf60cc5e09e8406e2cc1397214151627d02579513e",
    "Game/src/art/chram/motion/boar_die_s.rle": "071be8e3d9bb34ca8507e9637a6a204d5fbdff3056fb8c17e595f96ff30b62f0",
    "Game/src/art/chram/motion/boar_idle.rle": "579e2df298bac82e1274cd2650e5e8b73e05d6b686dee630eecad5a24d561d56",
    "Game/src/art/chram/motion/boar_idle_s.rle": "acf355feecccb2762ae31631b204a4c8d5f521db308504522b33c27f939643f2",
    "Game/src/art/chram/motion/boar_walk.rle": "1c98535816f92b74ecd30aa529000dc458c6e94c3bff7b1b5437fc7a89dae3ba",
    "Game/src/art/chram/motion/boar_walk_s.rle": "1aa3956d0838e204eca2ad13c22c9b7a04d3af2f815d0801c00e00467b683038",
    "Game/src/art/chram/motion/leszy_attack.rle": "9eb6874ff3f1a5b76d13f68a2b4f3c039a9c7d635dd44b2b72bf46b7254b64a9",
    "Game/src/art/chram/motion/leszy_attack_s.rle": "8f3a7211381a373ce88c2cf918b21d72d3be25b121a89e629330dde309d29c22",
    "Game/src/art/chram/motion/leszy_die.rle": "cd9c2de6490f2579f1965b4abbf34f803ed15df9da81c78c899b36c20c61a1c7",
    "Game/src/art/chram/motion/leszy_die_s.rle": "84919be7c3cc556496c6416480ea848ac30ecbb7c372c415c5d8402fcf52c286",
    "Game/src/art/chram/motion/leszy_idle.rle": "3bb7c2c123233330f59e88cf5eac07d12aa02ee2ee220ea2f1e8f561993ab6b5",
    "Game/src/art/chram/motion/leszy_idle_s.rle": "10e9b310f99b0e4da87532edba4088e35e61705866f0f66322cf702a12fac046",
    "Game/src/art/chram/motion/leszy_roots.rle": "5c9665ff276ba6d8d111eae3c948fa8c15ff56e408c2a007c88baa76a8041a4e",
    "Game/src/art/chram/motion/leszy_roots_s.rle": "b0ba0adca8baedf0478dcded850498b9ab07e8cfa19e811fcbdc5e7c2eec903c",
    "Game/src/art/chram/motion/leszy_walk.rle": "0a01524b47dc61fddba1ce5b8495582430da0c50579e8dd2684c2db77c41109f",
    "Game/src/art/chram/motion/leszy_walk_s.rle": "72946e0e39b6ffe1913eff3d370f1bbaf286923e30f834941489d7fec170f151",
    "Game/src/art/chram/motion/mage_attack.rle": "21ee49a20d4c3e3938e9d59ed10ea52ce95a20f823da3d97863bae00f2981735",
    "Game/src/art/chram/motion/mage_attack_s.rle": "ed055b76b157ccc6e56f3e066f1648b91ce37a217a751280dc026a0ea639e6cd",
    "Game/src/art/chram/motion/mage_die.rle": "95f091ef1c15832cd826f44400b42af4ff6ac170ab72534bf2e709965b1096fb",
    "Game/src/art/chram/motion/mage_die_s.rle": "2163385e7978981cce31fed0bd04d4c196685351339fb06bd23fa44f36d782c7",
    "Game/src/art/chram/motion/mage_idle.rle": "bb919e2c50062b080447ce796d3301b5e157b47c40e73bbbbd68112f2ebf4aff",
    "Game/src/art/chram/motion/mage_idle_s.rle": "48782baeef1170a01b081f39007f0cdd56e11b315e1bf4e21efa1e2f66091886",
    "Game/src/art/chram/motion/mage_walk.rle": "d9d09f4218c6e5774dd2f4f6cf28bb80a8647b5c36fc9b1043ad96d1789cb342",
    "Game/src/art/chram/motion/mage_walk_s.rle": "fcfc0d963fcf3db8eebcaeef4ec1cb64201c96a718312e7e80e71777d800a961",
    "Game/src/art/chram/motion/priest_attack.rle": "6ca77340a15406ea09808c2eba52be2ade5e91a902ab36b2a0322f483448728f",
    "Game/src/art/chram/motion/priest_attack_s.rle": "671c56c2c4635658f6d8ae61a441da33646a3ae74de68518c06e388c257b7790",
    "Game/src/art/chram/motion/priest_cast.rle": "33f5254e76b603d2f9c326a86ef757e96a619aef3ed1dea22ba93219aeda4b9f",
    "Game/src/art/chram/motion/priest_cast_s.rle": "5d64a44d519f9bc66f1f3a5dd2c0446ab21e16c83d521ec150f42f805d26dc98",
    "Game/src/art/chram/motion/priest_die.rle": "9ca691ef379520018c20d24ad33c89aebee0d8ce30b7e84944710efe401aeca5",
    "Game/src/art/chram/motion/priest_die_s.rle": "e6c243df22887a043bab69eea7e423173423ac4694de6a89919bc65b1197343c",
    "Game/src/art/chram/motion/priest_idle.rle": "74d86f694beceb710e88454d316a7bc03bee9587f0937ddca8f219e84a520a07",
    "Game/src/art/chram/motion/priest_idle_s.rle": "c8758d189dc628155df082e785859f4b57b3a4a48ff87edbe3a23378e0e9680e",
    "Game/src/art/chram/motion/priest_walk.rle": "4b55887822b97d08a8597024e6913d81d4c0b647cb698591753a9236cd55e46a",
    "Game/src/art/chram/motion/priest_walk_s.rle": "7a15b7b7dad79e95ffabedca42ed7febcde92bc42a77c48bad6965f33b974231",
    "Game/src/art/chram/motion/raven_attack.rle": "88bd7ee899b83bfd09182262c112adfbc4119642c7db03f000439f3a30716393",
    "Game/src/art/chram/motion/raven_attack_s.rle": "12a86d3e0a248e3e8be9a71ce9d50bb6b5adab9c8a240d35b45f54a100b2b347",
    "Game/src/art/chram/motion/raven_die.rle": "285d662c2973d93f9dcc18511ac5c68da2b17eea6c7cd83aecc1a1f33b2a6e2f",
    "Game/src/art/chram/motion/raven_die_s.rle": "1523ea71d7f84e6b42b681cb9303ccdae0a4873a4f1527bdc58812c9ace3c7ef",
    "Game/src/art/chram/motion/raven_idle.rle": "fb32f46f6481c270a27365d9bc723a663e6353f89c632d9b6356c90d70751c45",
    "Game/src/art/chram/motion/raven_idle_s.rle": "88ac8536e551721da89f21daba4ca51dd783622a333b04650ca5203179b972be",
    "Game/src/art/chram/motion/raven_walk.rle": "fb32f46f6481c270a27365d9bc723a663e6353f89c632d9b6356c90d70751c45",
    "Game/src/art/chram/motion/raven_walk_s.rle": "88ac8536e551721da89f21daba4ca51dd783622a333b04650ca5203179b972be",
    "Game/src/art/chram/motion/wolf_attack.rle": "d251f0336408ffb4fbe554e177f1055f2462e7a8be1daf69b4ec9cb9c3c13557",
    "Game/src/art/chram/motion/wolf_attack_s.rle": "16a24ff3844a65447ee5ee23bf1ca5a7c9853cedb67d1e92a2cd9eb87b32f390",
    "Game/src/art/chram/motion/wolf_die.rle": "079c5e22e57660f6ecbf8b27c3c64fbe79dc079bb71e1191b9f72303db20e012",
    "Game/src/art/chram/motion/wolf_die_s.rle": "09e3038057397c81d550eb93426f9def5f247346bca0f73ba27c97cf60fd71e3",
    "Game/src/art/chram/motion/wolf_idle.rle": "459c9a027547f098e102c95ea380e4271d68f05872ac5755640492444dd931c8",
    "Game/src/art/chram/motion/wolf_idle_s.rle": "72bd6cdc4c2d9534d82d10fdd6ca358889dea86a59af7fe33bbf51875a26b4ec",
    "Game/src/art/chram/motion/wolf_walk.rle": "7d1f3f38d93871705a364b096f12e03ec6899e4a4e5ca0a6d44818cbf080863f",
    "Game/src/art/chram/motion/wolf_walk_s.rle": "f2c56878cdc6f57b7c4408713347e459ee3aa6a91b4570733d0b3cb3d0ddb069",
    "Game/src/art/chram/roots_ground.rle": "a41ff3a2862e9f291e9a0ebf384eba60af70e4b59e51414b0386a51e958b7041",
    "Game/src/art/slavs/academy_retro.rle": "2198d2468ae138f28e5637532b41dde3e6883c87ce23df03ff9a91c4064d72a4",
    "Game/src/art/slavs/academy_retro_mask.png": "0e720570ec62f281aa6b8e7826526f33297825adc3dbc3b784c6939186a70c09",
    "Game/src/art/slavs/barrack_retro.rle": "9dab86a29db3ee5fb029ca36c79abb65d5ce7ce0798bf931a37ed3ba32829301",
    "Game/src/art/slavs/barrack_retro_mask.png": "9af7daaeb0c69055cb156c3533fe8ce7a505c75e2484ea1fefcdd97dc3324714",
    "Game/src/art/slavs/blacksmith_retro.rle": "4b77518f481371a701ee3cb5041e6819452ea131c5c9591d61b610b245eb011f",
    "Game/src/art/slavs/blacksmith_retro_mask.png": "af3edde0d01604e3ee0767c281cfcc900d398b8bd765527ee0d224776e233a12",
    "Game/src/art/slavs/castle_flags.bmp": "888227c75394c1c3831fc51988dda1afd4c3a170568720369ac009e9ee1f5815",
    "Game/src/art/slavs/castle_retro.rle": "829d5079924320859c194a158b4c9fa44d1633b156d5d4b8c66d6eb9f332d888",
    "Game/src/art/slavs/cathedral_retro.rle": "5cba1f184825cad1167213dd28d2e1a439025a855e7256290150ee6ce5a14be9",
    "Game/src/art/slavs/cathedral_retro_mask.png": "e17e4eb6480c3a423d807a218d696fa6e2dc3c3862fe60be14b6b8705a2d669b",
    "Game/src/art/slavs/church_retro.rle": "d793f979df2d62b9561a7a069a3036610d55f9a5f055343c3c6886b3fafee495",
    "Game/src/art/slavs/church_retro_mask.png": "6e1915727f9b99b8170ac3107b459299212f666e57d21653aecc3cd9f0dbf37a",
    "Game/src/art/slavs/egg.png": "f46fcbef602b00e391f8ba1fdcd51a77a96d6e021e5e0cc532df96b02fe533f3",
    "Game/src/art/slavs/farm_retro.rle": "5f7841c7714facb862b5ce896e56fe182596ed84b5aada7e0622fe917a3b33d6",
    "Game/src/art/slavs/farm_retro_mask.png": "c057fb705b7bb266a01c96eeffc85a2d2378dfc2cd4d84cbf28b4f1c1341690a",
    "Game/src/art/slavs/fort/gate0_anim.rle": "553b7c8907b1f0d16bb6dac210b7d6711ad6154ba266bf83699113f1d41ab9a6",
    "Game/src/art/slavs/fort/gate0_build.rle": "cab0244d6d12dcb86ef68d430b1e7ddc4f4812bb14539c2e33654b5a28311691",
    "Game/src/art/slavs/fort/gate1_anim.rle": "91c1e76239355a0d47c7902453d4b0bef60d82cbe809fdd6dea990fe07df0a25",
    "Game/src/art/slavs/fort/gate1_build.rle": "07481599d2677d291f7580eca12b116e4647b53ad62d60f66ec8de05224549a9",
    "Game/src/art/slavs/fort/gate2_anim.rle": "8757048d36ddce4b23ec6335871db7c90bd08e25eb17d54f466dfd7457ea46a5",
    "Game/src/art/slavs/fort/gate2_build.rle": "1ac07c4c81fa13af5ec6ff2d4d37e4bb7b8b42a01c5b7e91a425bbf987f8093e",
    "Game/src/art/slavs/fort/gate3_anim.rle": "f4fc41215490e75a6e11646348ac5354c342333978049b8d94fa579e4c0b69eb",
    "Game/src/art/slavs/fort/gate3_build.rle": "060c88bb55e68d1db0f4972e2fd7eae8b95f8febfe913fa306515a7e7390ff96",
    "Game/src/art/slavs/fort/stolp.rle": "fadff43c7540c9606916d609e3de338d3714f82ce13002f09a9f3f218035d941",
    "Game/src/art/slavs/fort/wall_build.rle": "e8774243abb9f5049ddc38c28fd5887c12e2d486231e80624f472da97e617152",
    "Game/src/art/slavs/fort/wall_horz.rle": "60e3150fb6058babc760604ac27100de19c9a4f9d5b888e0f48e641024ebeba1",
    "Game/src/art/slavs/fort/wall_horz_dest.rle": "6c4cfcb5400620caa1fa4d86947aa914bf7d9a85d10bc9e6b3c7302789e02770",
    "Game/src/art/slavs/fort/wall_tower.rle": "96d7469d1737acb03ca0c2fcfd39f6da846f573fdadb27dfb48fe051f9c2b731",
    "Game/src/art/slavs/fort/wall_tower_dest.rle": "19343271b3e151923e0c12ad967f0c34874383f319b776cbead62aaa27d75ee8",
    "Game/src/art/slavs/fort/wall_vert.rle": "9099b76d922fbea1b63dacec51b76223d25911d4a58848ced8fbf6519cac8d3b",
    "Game/src/art/slavs/fort/wall_vert_dest.rle": "58ce1f357c365e5bf8925a65b95f061cf4892923566a29091b33a08af2770a27",
    "Game/src/art/slavs/harbor_retro.rle": "93f51965c09ac64032fa7e951609fa172d1cfb558f9d2e05d9e526c79d723444",
    "Game/src/art/slavs/harbor_retro_mask.png": "7626faa6f6be236ee35dc1edef8a9b25b5c320c4437fe2e192d49a8e8e73175d",
    "Game/src/art/slavs/hen_icon.png": "abb291214c5d1a0320a07930056d8ae86ba22bcd0edece4953c974b6f27c4d93",
    "Game/src/art/slavs/hen_walk.png": "b0c32f4c1fa81505933b087a72fbc1567004880ab54e844699ff9c9030abed7d",
    "Game/src/art/slavs/house_retro.rle": "055529ed088e354d6a6be3580ff19ac38a849d20dd6ccd862c43c69ca0369c34",
    "Game/src/art/slavs/house_retro_mask.png": "8334b9e3bf2c87fbd69bfbb5400c10217e908662bf82afde13f84de9761ba53b",
    "Game/src/art/slavs/lumber_retro.rle": "154faaf2d4ab4e7094cf0902471b70f486e9841f7f92cc3b0ef097bfb6c4b131",
    "Game/src/art/slavs/lumber_retro_mask.png": "22b2720b6dd2c395b18e060e80d59fea440da2d1cd53ca55cd55b6a39dce83bc",
    "Game/src/art/slavs/magetower_retro.rle": "678f8e064eded99c5fbfae8595641905ddcb6c41775e80953ef82b898a7fc723",
    "Game/src/art/slavs/magetower_retro_mask.png": "571b4e3a8e2a8e99555d7f7cf6bd45cea2b26734a5ae854c845979fdea5bc5bc",
    "Game/src/art/slavs/market_retro.rle": "2991bd409586f616f411c7b427463b2ce2b90fd168f47f7a4cbd5592fdb5ac3d",
    "Game/src/art/slavs/market_retro_mask.png": "412ad734fa09235d9d7e316379e2d916f103fbe539c738d7cd69ab0f2138478d",
    "Game/src/art/slavs/outpost_retro.rle": "ed405311011ad2d4ebd7e735a9ca3c9743c4d528ded2f7d11ee9a45bbd2a9c33",
    "Game/src/art/slavs/outpost_retro_mask.png": "9a52df5d5aaf7b7b6d0b499a2274d7184e790eced522226be9d1c50073742d8d",
    "Game/src/art/slavs/stable_retro.rle": "ca2090923cabe8ac7371df45d567ff9b978edb2fe5b304314c29c6c3044b5210",
    "Game/src/art/slavs/stable_retro_mask.png": "1cbab81705ea67142d93beac9543d57be6f1d44b5bc84d087824c5c3ff7b9608",
    "Game/src/art/slavs/storage_retro.rle": "48c466807357cafaad6a96780610dbe43a329d1e8a15acdfc57cc504def67bf6",
    "Game/src/art/slavs/storage_retro_mask.png": "3ce02d676b98d0d9f0a2390db305a48c5439ec10361339f30643f4ad78e93543",
    "Game/src/art/slavs/tavern_retro.rle": "f8a6e5e5966ff086d599be304ab484ef4612af5ef44c5eaf55e493901cc022cf",
    "Game/src/art/slavs/tavern_retro_mask.png": "478261d8e392005a1a358996f2eeadb768dde6390fe6b70116553652a676bfe4",
    "Game/src/art/slavs/tcguild_retro.rle": "b207d9296c6ea0b2d2d91d45915f4fd44f324c8f71b5d2f951806fba836c67ec",
    "Game/src/art/slavs/tcguild_retro_mask.png": "e501f49f008cbf43f6025c9b7b2d8fa8d881bdd760f4d7d116494e05445ac4d9",
    "Game/src/art/slavs/workshop_retro.rle": "14cc6461105b86ed639f8bf7778fefb177ce7d25a8fa7861e65ae5e714f8e984",
    "Game/src/art/slavs/workshop_retro_mask.png": "8ebc7213664261021ad41efba7233f97efb4284a12c88375f310ea9555053b91",
    "Game/src/art/sound/bear.wav": "f5ed67ed5b4d99035f962d7812b1e3dcf9e49516b2853aec1da0c6d53a274ced",
    "Game/src/art/sound/boar.wav": "971ffefad77b170f97e6ecb4867551ca0639559bbb0eef7a5975b1daa5b4aaa1",
    "Game/src/art/sound/hen_egg.wav": "f2cc25496d2c16e7ba122a7fe5885170b25ec48e885725be561f69efb5cfc361",
    "Game/src/art/sound/hen_order.wav": "af8fa01b88d1c64142a2c39b2d549f18e0a6c25dc3cafcde014b7f2a0915f3f4",
    "Game/src/art/sound/hen_select.wav": "4322181cf2007b713e9686b95b903ce8077b10559bc4e9ff9d432cdd17be053e",
    "Game/src/art/sound/leszy.wav": "348d6c743fe1e84dfad8c054d1f0617946d18795ec018a69fac941c469fb3ba9",
    "Game/src/art/sound/raven.wav": "e5af11884eb76017871216d73f54ccfa8f0f86cfa7cfe0f8d8070d1c0c81ba6c",
    "Game/src/art/sound/wolf.wav": "07a135968aceb6d24771cf06cc40a1d2f6d52f5d2e5a171be4c5d5cb0232f1ac",
    "Game/src/src/army/motion.ini": "6b85f04641bc3755438958fa94bb99e477eca0b7900e1a7636ef2808a2ed986c",
    "Game/src/src/chram/motion.ini": "636d45ef70ca1d08b7edafc11e5e3ba098e646e898190e697dbc938fb1d775a2",
    "Game/src/art/army/tribal_attack2_s.rle": "6a03e69fa7dc2fda07d65edeb82f2336a1b6f2706fd00523b845e5eab9272529",
    "Game/src/art/chram/motion/boar_attack2_s.rle": "e8ccc43bf5c077fe8849d8ece257441700dd440cc6578f9772ac4542479ad236",
    "Game/src/art/chram/motion/boar_attack2.rle": "45fa5bb6d318e98af40150fa05a80c17540bdb27c92878e56dcbf7445ef8c9a1",
    "Game/src/art/chram/motion/wolf_attack2_s.rle": "30751b9e8da8a24ae03ff67b8d53ef7466227dfcaddb14bb369083413f262f35",
    "Game/src/art/army/tribal_attack2.rle": "823ab496a2cb438caa1d25057a993bb0ef6c886af1c7d9c69709cb58a5529f37",
    "Game/src/art/chram/motion/wolf_attack2.rle": "6e9851dfb0619f0af6532f0b6e177216ea39341b75b18985fd989b6c2c6f1c36",
    "Game/src/art/army/watcher_eye_s.rle": "c041973e5fd09e7c626dd7ef019398f745b11c4375c24498322aed69a6bfe643",
    "Game/src/art/army/watcher_eye.rle": "0f1bd9138d0e30b47403ccc25c741d2bf1cbac9746833f687a372291f661b1b0",
    "Game/src/art/chram/boar.png": "881901de07c385290337217fb34f388e39fa01240bb50e7e9b5954173c4555cf",
    "Game/src/art/chram/grove.png": "19b5961c9d757eec8c5ae78b46b22d2869d0bc05507fe9247a367327257aee72",
    "Game/src/art/chram/icon_bear.png": "2cea9233e065622111cea62c645d2676dbc0d4db4e2802b4ab5eb62132cbb761",
    "Game/src/art/chram/leszy.png": "90c0680ad004e95ef59377c6b419a8a6a3ead3a1ba0dd82e793a9158e5716433",
    "Game/src/art/chram/mage.png": "23f15265f735b02dace7a0f7523cd82bee6fe590ff7babf90479d06f2ddeca61",
    "Game/src/art/chram/mist.png": "e5c64854926b573dcb91f9e1ab33d140c8fdb129803a36252dc2a3c73b580869",
    "Game/src/art/chram/raven.png": "5c22b8c507b7a504a74af3c9c855f6e3ae53a9715e6f9582b9b28c218718b8a8",
    "Game/src/art/chram/wolf.png": "52f6947be8cbafe104e4de10e792a158a8e72ccd72430a7216dd67f5b39db286",
    "Game/src/art/slavs/academy.png": "b48eaba2e57c59da331f59a8f985ead3bb69f2422faf30eebf4f73d7f6a6a3e3",
    "Game/src/art/slavs/academy_mask.png": "e04096ffa868e50ad34f5524ecdb04cd681ed54b218ff293bd746077938e134b",
    "Game/src/art/slavs/barrack.png": "ea3ea9afd819ced03ee4b22ee2a896212681c0c9272734b157814d38c5313af1",
    "Game/src/art/slavs/barrack_mask.png": "ced9b263c2c73e855d0d26d5a77dba01f2df94c2ad1972ddf4c2ec502cdb02c9",
    "Game/src/art/slavs/blacksmith.png": "b8d3b448669cb5756f3c662b526f070ebc9cc4702a29d6862e8146fdb0d5582b",
    "Game/src/art/slavs/blacksmith_mask.png": "4e99731d56d5270c25ac7827ac4daa072bd3bd2c823b2025177228294b1865cd",
    "Game/src/art/slavs/cathedral.png": "a1a6d16556e866280a6f55a2879d61fd85b2e6c6e3d8db0f5d14a5c8e7af7384",
    "Game/src/art/slavs/cathedral_mask.png": "91a4739e8c2a4c64af89df91b9e1b500fa4d859534ec7b69cd22f0bfac13df96",
    "Game/src/art/slavs/church.png": "c4401a85512ea8fcbb6aa2318f51aa84de9fc5729b3e775d7b8008cb2b14ca3b",
    "Game/src/art/slavs/church_mask.png": "e92ab6409bcc9b2347aae73800cf38f05f0ed80b4ca9e10ad272ab479461dac4",
    "Game/src/art/slavs/farm.png": "e53fe3fa14dfc86c4719b7b9b78d396b81dcc98b81e2e46faf53d5fe32c88692",
    "Game/src/art/slavs/farm_mask.png": "ed5809aae837d094c8afc6d0fff56df433ed8125e95cb54c33ef13be7b0f13d3",
    "Game/src/art/slavs/harbor.png": "326d42a65111613a543439e8d9466b82cfd9707a94ce5e1d18d2340dc8707983",
    "Game/src/art/slavs/harbor_mask.png": "71225cbbbdc0eec391df57fc5d82c982e1f46417f60e69ee2952476d2fac8f22",
    "Game/src/art/slavs/hen.png": "1cde54388bcf13d2e815cdc55b812e09cb3a77b9f1d3fef4608bafaef526e651",
    "Game/src/art/slavs/hen_die.png": "9f2528e476e37a9af25d9f20a92ab131a3d1ca1fbb99f737d55c54d2da3cb4dc",
    "Game/src/art/slavs/hen_egg.png": "2e1bd161a2bb34174189a6fdb659493c36dc01c7f269da7e29269f040f288f20",
    "Game/src/art/slavs/hen_idle.png": "aa5cd1f72a15b641c65747ca2464e58bed1f28d2ed279e069338413b0eb91f1c",
    "Game/src/art/slavs/hen_peck.png": "52a06b6c965297ac90908ae0154d7a2ce77018d990817781200357cd40d95cef",
    "Game/src/art/slavs/house.png": "0bba928e766f7984dba4908cf9cb38d71c9028f7e769c16b92694e62277b4c06",
    "Game/src/art/slavs/house_mask.png": "dfe3c92a7def5417925c3f3d2865acacde43c523a2284cddd027d076adc5163e",
    "Game/src/art/slavs/lumber.png": "deda38f1bccc12a27f8a10ff81d9ffc47b55f0b47bf23bdfcd6c73e8f03b6008",
    "Game/src/art/slavs/lumber_mask.png": "350b2d3f96c89bd7c2ac2abd5bbfaf11fe61d07d007f1603639e915b53362104",
    "Game/src/art/slavs/magetower.png": "1ca8c1702f7f80efcd28ddaccfb67a0815a0f3ecd04f28ce79e09ccd01ff90ad",
    "Game/src/art/slavs/magetower_mask.png": "9f8b1379e7e5252c0e9f2dfe128e58aa867fefea1edb15a9ded30a67ccba67de",
    "Game/src/art/slavs/market.png": "9012a13f92939e5f292671d4f1ba0f96a7a50b350e603be37c2900d8c5e8f039",
    "Game/src/art/slavs/market_mask.png": "1f3ae77c714d621b7e2cb99074b4686c3778ad8e841d9ba315cdf214b95750d6",
    "Game/src/art/slavs/ot/academy.png": "799463044a087641659b81c20ae5cb4e3b5281ffa3aa6e3ef6ba8279f7607ce4",
    "Game/src/art/slavs/ot/academy_mask.png": "f6d5220865881412addd7dc186045a428eed05b9dc0ace2022a605fdcb588ac3",
    "Game/src/art/slavs/ot/barrack.png": "9f3b70167f164b40e3243c1f076ff67367fb6c003e55bd2a7ade5cbafd06cb86",
    "Game/src/art/slavs/ot/barrack_mask.png": "a7b8f5f644725e0c25f76c1ab3d03d9b01ddd7872c5aad17eac4e3a89c109763",
    "Game/src/art/slavs/ot/blacksmith.png": "389a12e18402f22babd1a7c254887116103dac5164ed0b4ab065719bfd34bb29",
    "Game/src/art/slavs/ot/blacksmith_mask.png": "5c121a505b645479b54eeb7e00889719d7319bc13ced8e28a6823643bb41435c",
    "Game/src/art/slavs/ot/castle.png": "b3b25c26d39f23b7d68e3beb5aa870915b0c276004f91f247d260b1991a9f0ea",
    "Game/src/art/slavs/ot/castle_mask.png": "8b3f9eb121a3d9a519f88ebdce2a7ec046c791e11539b2bbb0ece010c45c0455",
    "Game/src/art/slavs/ot/cathedral.png": "1a39f6cdd20942d08f04cb859ab7b7ee42c25d805358b79cdbad50e39b84c938",
    "Game/src/art/slavs/ot/cathedral_mask.png": "963b520e30c7e18a49861b4eee87e9e4c0789dd8f9f4cb1cf5be89fccd10de88",
    "Game/src/art/slavs/ot/church.png": "00591ee18187e45c7c1fec3a25886bcb7c3e27c6ebd2112520c5edf1efbe7415",
    "Game/src/art/slavs/ot/church_mask.png": "606484019b0126eae390489b570cfd9425ece4ab137f322b44b1eb532ff5666e",
    "Game/src/art/slavs/ot/farm.png": "bbe0259df75c6ac7de3751e4ba13d2657cdc58c08bcb175db4876aa00f7c9159",
    "Game/src/art/slavs/ot/farm_mask.png": "b4911a1d0b8817f12b946e2193d352fd7e6dae5d2367d241bcf156465b7c6e47",
    "Game/src/art/slavs/ot/harbor.png": "5d0a5a18a2f0beb4530cc7565c2a35135a660d8a0986e2427e44852adb0768b6",
    "Game/src/art/slavs/ot/harbor_mask.png": "678fef35606ec8c4f8418d73e5e9df144a93a1314c4daf8d672f4083050d1c83",
    "Game/src/art/slavs/ot/house.png": "9c4b928c95b982ae69283950f9c3e94a4bdc34441b6811b5e50c25ee565130c9",
    "Game/src/art/slavs/ot/house_mask.png": "4b44246ed4f2b6b4ff1c3f4404aa367a24437abf8c1f96253a3f4bf03335629e",
    "Game/src/art/slavs/ot/lumber.png": "76209fff03a684b4e13d4112f5e8c2578488ef5d5d92ec00b778c73650653401",
    "Game/src/art/slavs/ot/lumber_mask.png": "551bb8b50d2f317ad191b5ca73a634f03c9ff66795663a3fd21aa09179b00a2f",
    "Game/src/art/slavs/ot/magetower.png": "041c483c178f87731b0d93fe82bd912b48c72bfc948ec7a52a990c3528f76fb4",
    "Game/src/art/slavs/ot/magetower_mask.png": "ef3f700db87e406b85c1f7896751436362ce5eba9c9b2970f29bb6e0bac027ef",
    "Game/src/art/slavs/ot/magicgateway.png": "61ea01b76b8e5ba12fe3290aa46e4def67f820e4f701fd4e553c229bf47429b4",
    "Game/src/art/slavs/ot/magicgateway_mask.png": "96a8ce17f387fac459699ccc8ddb26988ecb4ee7a812819126263c508c055d27",
    "Game/src/art/slavs/ot/magicworkshop.png": "b9435ff3819754ccc35fd3f69307cba1146b80812d05732d45b5ef2afad8b7af",
    "Game/src/art/slavs/ot/magicworkshop_mask.png": "51a9e0a7a381e6730c7132502ffded3f593ddf22379c37a9e4456d74ff888a89",
    "Game/src/art/slavs/ot/market.png": "7db6847c8aa9c74c9056baeb6ae5a466649b39c445fdf0b6b3dab29d769d8d33",
    "Game/src/art/slavs/ot/market_mask.png": "6d6949e8fa3ade17525191999fc611623ace65f1220c77666a0064e89f5a6e18",
    "Game/src/art/slavs/ot/outpost.png": "8c36f57be6d42ec0c34dd5d629eadc51ce819d194d8503c8b9b465fbdbfcda37",
    "Game/src/art/slavs/ot/outpost_mask.png": "c457e47f8ded0eda700a897d75236c9b1f2bb5296cdb4d0624d1166d63ae5228",
    "Game/src/art/slavs/ot/stable.png": "8d720de336b93d7c34aa05fd8750ebd1920aa0cae2afdf7bceee9e289d4f9369",
    "Game/src/art/slavs/ot/stable_mask.png": "dead7c03171c745dec6cfdcae662a905cfa5022239546f2375a62e4ec7a557e3",
    "Game/src/art/slavs/ot/storage.png": "212509edbe93b41810b9401b6851c3dc03b8267cfb20642807ea470d90a8314e",
    "Game/src/art/slavs/ot/storage_mask.png": "6ed055be7c9e908ef6d79bcee3680f352d0162bbdf890dc08fe6a66d05a1aeff",
    "Game/src/art/slavs/ot/tavern.png": "8dee70f2bad2c18d3c7f7f607cfc67acffa7eddd7395e040b81bb0a09e4c35c0",
    "Game/src/art/slavs/ot/tavern_mask.png": "0764bcb17ffb4af3c66efe573a7ab1021cda3792de8115203e910762881518c7",
    "Game/src/art/slavs/ot/tcguild.png": "6444132ba1df51b0d75782dc3099eaae051df0fed8171a1be40bba6498906d7c",
    "Game/src/art/slavs/ot/tcguild_mask.png": "4a9dae82eb698882f78dd347e36b62aed8374f61e7b41f0c23d6a3fd3120967c",
    "Game/src/art/slavs/ot/tower_stone.png": "9da444444aaeef7b2ad889f22cff7d85d5dde685f483fba6ad4aa5e9dd04bc86",
    "Game/src/art/slavs/ot/tower_stone2.png": "c7a69dfa0e766d65557b806caafb60e4ba97cc94594c3418fe317a866bbe7226",
    "Game/src/art/slavs/ot/tower_stone2_mask.png": "26a8f15e34f56e4846811e18d9fd260aca40b4efa717ab3c27683404c48e9e6d",
    "Game/src/art/slavs/ot/tower_stone_mask.png": "26a8f15e34f56e4846811e18d9fd260aca40b4efa717ab3c27683404c48e9e6d",
    "Game/src/art/slavs/ot/workshop.png": "2f184f39d20cd469862bfa5070adbfe3ca9eac7c23b5006f0b7f5462f7498b32",
    "Game/src/art/slavs/ot/workshop_mask.png": "38b4e1d47e237a1ca0662a1461d3be710ef63d0b63715bc0fa871346a3350bb3",
    "Game/src/art/slavs/outpost.png": "509bfdf38c88a40a085259409e047e6666a25f9190dd3d643e95b2dbcc4c02af",
    "Game/src/art/slavs/outpost_mask.png": "acc0370bd4cd2c9f3ad96171e4db3fa767ae988447021d4d6b1d097cb16d8492",
    "Game/src/art/slavs/pack/die.rle": "1cf7975b75c5ef10f677f0cf8ee54bf3e746b970df74371cd7a9e8805c178aea",
    "Game/src/art/slavs/pack/idle.rle": "de3fc90218a871d9896fef39504ea496d707b060154f82c831698bc2f5823753",
    "Game/src/art/slavs/pack/walk.rle": "76263076563999d1c90b8138196df044067d237b2d857f150c176d56e33def47",
    "Game/src/art/slavs/peon/attack.rle": "7a52cd548545a316a7ca5d35830e5d2718c8f7fdaec760de049c1ba33239a49c",
    "Game/src/art/slavs/peon/attack2.rle": "170e85b6423b91f71dd0ca88195359bd6084391fd5ca995058577ac2bfb9e5b7",
    "Game/src/art/slavs/peon/build.rle": "09ef8d1d6a0c1319fe30ba35a5474dab7fe98bc290dea4293dc3be28a6933679",
    "Game/src/art/slavs/peon/cut.rle": "07a11469f19099b3e91ac986e6b975bcaabcfc4bbe8b8b8509617b34be1d2c2d",
    "Game/src/art/slavs/peon/die.rle": "65e5bc21cb23f5bf56ade06ee51d61c7b01400a18c077a3a62f62a15cc254826",
    "Game/src/art/slavs/peon/dig.rle": "ec3d404967cbc3244b0cc1cbfa4be934d2286303ea49580befaa1188da867940",
    "Game/src/art/slavs/peon/food.rle": "9cb975af724f63cffd2b8fcefea8c052b26229f7164ecd2ef3ced90b73e3163b",
    "Game/src/art/slavs/peon/gold.rle": "33bb7952fbe927a1e589b168a027f360d391bc320e239758fc2286646ba36513",
    "Game/src/art/slavs/peon/idle.rle": "56c880caf28f72faee3e95fba3a4ad6edcdde1a2ab1684753651735db81639dd",
    "Game/src/art/slavs/peon/kirka.rle": "af7e10aa394355a5826fd86c8371dfed34ab4c1b3c36f70c6f4e5f48f524cd0a",
    "Game/src/art/slavs/peon/meat.rle": "8ef9547cc7a09b092710ccbad06f973763ded2b7a3a68b2a1dac43132dffa797",
    "Game/src/art/slavs/peon/milk.rle": "704c110361fdb5454666c0658a77d0b67f65601da95fb967272f35700cc6a5a3",
    "Game/src/art/slavs/peon/milk1.rle": "335607756e95f31fd75ce51e929a46676189e5fe9e09ef119eb39fdda426612d",
    "Game/src/art/slavs/peon/stone.rle": "f609c104d8fbb3b1e048c106bcfa5e65e288303fb18184e3bb48e48724308b15",
    "Game/src/art/slavs/peon/tree.rle": "783f9acc65bb34d447619eadd0fc1d8f508e8412be05536f7a70bdd5c00f8864",
    "Game/src/art/slavs/peon/walk.rle": "cbe0094c919c4e68dc9e4cf8199d724c86e14d7b7871c0790abfb82493a0504e",
    "Game/src/art/slavs/stable.png": "222ba47604a8d13f741074e6b4ba412461379906c9d94620a4bcf83b1275351e",
    "Game/src/art/slavs/stable_mask.png": "2419d1de985fd1143e967c9c7bfa4ddf69a48d5d56cb061ba01afdfbda213790",
    "Game/src/art/slavs/storage.png": "1e219b50bcc66236061117cd992f253184e9c65d160b66d68c35f16e2d7c41a3",
    "Game/src/art/slavs/storage_mask.png": "2873a7a169b82fc56b31f339924da12c3ca318d48e490cd29b33d30297c4a7c0",
    "Game/src/art/slavs/tavern.png": "c4e8d2dcb958af9289e9cccd22ec5c7fbf8e49e1719436a0f7c1e5f8ea5a13cf",
    "Game/src/art/slavs/tavern_mask.png": "68b721699bb2220e740cef018c24ad3d1fb51ee3f29d07463537d9093fc64d85",
    "Game/src/art/slavs/tcguild.png": "35297b7a664d90bc71703a4a70a87f4cabc715bb8eaf5567553e4dd34c60e6a2",
    "Game/src/art/slavs/tcguild_mask.png": "c7fca4aecf7627cf47651a81f5f875a0f0fbe11d7df9c5402f3158c435a1a98c",
    "Game/src/art/slavs/workshop.png": "f234ec87f5d5e8b601f8cecdb1962ccaf3b67c706b0b0cbc4942038f0a1622a7",
    "Game/src/art/slavs/workshop_mask.png": "614c952092ea36154a25b5902448105300beccb95ab6104272d6f724c0e00501",
    "Game/src/art/sound/CREDITS.txt": "f34d9ac88e138da74e37fd7a5e97c22efe2a27140b05dd2a19829f221b255b3f",
}
def check_name(n):
    if not isinstance(n,str) or not n or len(n)>240: raise ValueError(f"Bad path {n!r}")
    parts=n.split("/")
    for p in parts:
        if not p or p in {".",".."} or p[-1] in ". " or any(ord(c)<32 or ord(c)>65535 or c in '\\:*?"<>|' for c in p):
            raise ValueError(f"Unsafe path {n!r}")
        if p.split(".")[0].upper() in DEVICES: raise ValueError(f"DOS device {n!r}")
    low=parts[-1].lower()
    if low in FORBIDDEN_NAMES or pathlib.PurePosixPath(low).suffix in FORBIDDEN_EXT or (any(x.lower() in {"src","tests","local-test","local_tests","test","test-fixture"} for x in parts) and n not in PINNED_RUNTIME_DATA) or low.startswith(("start_vps","test_","smoke_","localtest","local-test")):
        raise ValueError(f"Disallowed production payload {n!r}")
def canonical(files):
    if not isinstance(files,dict) or not 1<=len(files)<=1600: raise ValueError("File count")
    seen=set()
    for n,h in files.items():
        check_name(n)
        if n.casefold() in seen or not isinstance(h,str) or not HEX.fullmatch(h): raise ValueError("Invalid manifest entry")
        if n in PINNED_RUNTIME_DATA and h!=PINNED_RUNTIME_DATA[n]: raise ValueError(f"Unreviewed runtime data content {n!r}")
        seen.add(n.casefold())
    return "".join(h+" "+n+"\n" for n,h in sorted(files.items())).encode("utf-8")
def payload_id(files): return hashlib.sha256(canonical(files)).hexdigest()
def validate(root,files):
    canonical(files)
    actual={}
    for p in root.rglob("*"):
        if p.is_symlink(): raise ValueError(f"Symlink {p}")
        if not p.is_file(): continue
        rel=p.relative_to(root).as_posix()
        check_name(rel)
        h=hashlib.sha256()
        with p.open("rb") as f:
            tail=b""
            while b:=f.read(1024*1024):
                if re.search(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----",tail+b): raise ValueError(f"Private key marker in {rel}")
                h.update(b);tail=b[-128:]
        actual[rel]=h.hexdigest()
    if actual!=files: raise ValueError("Payload differs from verified manifest")
def elem(p,tag,**a):return ET.SubElement(p,f"{{{W}}}{tag}",a)
def ident(rel):return hashlib.sha256(rel.encode("utf-8")).hexdigest()[:24]
def guid(rel):return str(uuid.uuid5(NS,rel))
def author(root,files,output,version,fixture=False):
    validate(root,files)
    if not fixture and "OpenTzar-FINAL-RC1.exe" not in files: raise ValueError("Missing public client")
    if not re.fullmatch(r"[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,5}",version):raise ValueError("MSI version")
    a,b,c=map(int,version.split("."))
    if a>255 or b>255 or c>65535:raise ValueError("MSI version range")
    pid=payload_id(files)
    # Full content-id separates installed versions and installer families, retaining rollback.
    flavor="fixture" if fixture else "public"
    key=chr(92).join(("Software","OpenTzar","Installer",flavor,pid))
    wix=ET.Element(f"{{{W}}}Wix")
    pkg=elem(wix,"Package",Name="OpenTzar Multiplayer Fixture" if fixture else "OpenTzar Multiplayer Beta",Manufacturer="OpenTzar",Version=version,Scope="perUser",InstallerVersion="500",ProductCode=guid(flavor+":product:"+pid),UpgradeCode=guid(flavor+":upgrade:"+pid))
    elem(pkg,"MediaTemplate",EmbedCab="yes")
    ET.SubElement(pkg,f"{{{U}}}WixUI",{"Id":"WixUI_Minimal"})
    feature=elem(pkg,"Feature",Id="Main",Title="OpenTzar Multiplayer",Level="1")
    standard=elem(pkg,"StandardDirectory",Id="LocalAppDataFolder")
    base=standard
    parents=[]
    for i,part in enumerate(["OpenTzarInstallerFixture"] if fixture else ["OpenTzar","Player","MultiBeta"]):
        base=elem(base,"Directory",Id=f"Container{i}",Name=part);parents.append(base.attrib["Id"])
    install=elem(base,"Directory",Id="Payload",Name=pid)
    dirs={"":install}
    for rel in sorted(files):
        parent=""
        for part in pathlib.PurePosixPath(rel).parts[:-1]:
            full=parent+"/"+part if parent else part
            if full not in dirs:dirs[full]=elem(dirs[parent],"Directory",Id="D"+ident(full),Name=part)
            parent=full
        cid="C"+ident(rel)
        comp=elem(dirs[parent],"Component",Id=cid,Guid=guid(flavor+":"+pid+":"+rel))
        elem(comp,"File",Id="F"+ident(rel),Source=str((root/rel).resolve()))
        elem(comp,"RegistryValue",Root="HKCU",Key=key,Name=cid,Value=files[rel],Type="string",KeyPath="yes")
        elem(feature,"ComponentRef",Id=cid)
    for rel,dirnode in dirs.items():
        cid="R"+ident(rel)
        comp=elem(dirnode,"Component",Id=cid,Guid=guid(flavor+":"+pid+":dir:"+rel))
        elem(comp,"RegistryValue",Root="HKCU",Key=key,Name=cid,Value="1",Type="integer",KeyPath="yes")
        elem(comp,"RemoveFolder",Id="E"+ident(rel),On="uninstall")
        if rel=="":
            for i,container in enumerate(parents):
                elem(comp,"RemoveFolder",Id=f"EmptyContainer{i}",Directory=container,On="uninstall")
        elem(feature,"ComponentRef",Id=cid)
    ET.indent(wix)
    output.parent.mkdir(parents=True,exist_ok=True)
    ET.ElementTree(wix).write(output,encoding="utf-8",xml_declaration=True)
    return {"payloadId":pid,"productCode":guid(flavor+":product:"+pid),"files":files}
def main():
    p=argparse.ArgumentParser()
    p.add_argument("--payload",type=pathlib.Path,required=True)
    p.add_argument("--manifest",type=pathlib.Path,required=True)
    p.add_argument("--output",type=pathlib.Path,required=True)
    p.add_argument("--version",required=True)
    args=p.parse_args()
    m=json.loads(args.manifest.read_text(encoding="utf-8"))
    result=author(args.payload,m["files"],args.output,args.version)
    args.output.with_suffix(".payload.json").write_text(json.dumps(result,ensure_ascii=False,indent=2),encoding="utf-8")
if __name__=="__main__":main()
