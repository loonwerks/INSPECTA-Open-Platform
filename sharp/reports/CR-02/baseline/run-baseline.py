from pathlib import Path
import json,subprocess,time
root=Path.cwd();out=root/'reports/CR-02/baseline';results=[]
components=['seL4_MavlinkFirewall_MavlinkFirewall','seL4_RxFirewall_RxFirewall','seL4_TxFirewall_TxFirewall','seL4_LowLevelEthernetDriver_LowLevelEthernetDriver']
for board in ['zcu102','qemu_virt_aarch64']:
 for comp in components:
  for target in ['test','verus']:
   name=board+'-'+comp+'-'+target+'.log';t=time.monotonic();print('START',name,flush=True)
   with (out/name).open('w') as f:
    code=subprocess.run(['make','-C',str(root/'hamr/microkit/crates'/comp),target,'MICROKIT_BOARD='+board,'MICROKIT_CONFIG=debug'],stdout=f,stderr=subprocess.STDOUT).returncode
   row=dict(board=board,component=comp,target=target,exit_code=code,seconds=round(time.monotonic()-t,2),log=name);results.append(row);(out/'results.json').write_text(json.dumps(results,indent=2)+'\n');print('RESULT',json.dumps(row),flush=True)
