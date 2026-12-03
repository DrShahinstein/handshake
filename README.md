# handshake

A small, from-scratch implementation of **UDP NAT traversal**.
Two peers behind NAT exchange a link, punch through their firewalls, and hold
a direct peer-to-peer session — no relay server, no account, no hosted service.

## Why

Can two nodes on a network communicate with each other?  
On a LAN, yes. On a WAN, it used to be yes, but now it's no.  

The reason is that most of us access the internet through a CGNAT.  
Even though your public IP is supposedly your visible address on the internet, that address cannot identify you.  
This is because many people share the same address with you.  

So saying "I want to connect to the person at IP address 1.1.1.1" is an oxymoron.  
1.1.1.1 is not a unique node. There are many of them.  
An address like 1.1.1.1:3030 —which we technically call an "endpoint"— can actually identify you.  

So, in the public realm, it's not just your IP address that identifies you and makes you unique; it's the temporary port associated with it.  
But even if you know this, you can't send this information to a peer and expect them to send you any packets, because that packet will drop before it even reaches your modem. 

The reason is that, by its very nature, CGNAT does not accept inbound packets.  
So, can't we get two nodes to communicate with each other without needing any intermediary? Is there absolutely no way? There is. We call this process NAT traversal.  
Our solution is going to be UDP hole punching.  

The long version is in [docs/EXPLAINER.md](docs/EXPLAINER.md)  
The frame format and handshake are in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)  

## Showcase

<img width="809" height="477" alt="ss" src="https://github.com/user-attachments/assets/fcd8a8ec-d3b8-4af0-a1c7-7688d1a0b9bf" />

You might want to try this with a friend. Instead of the loopback address, you can paste their public endpoint address or their exchange link. If you both punch toward each other's endpoints at the same time, a peer-to-peer connection will be established. You'll then enter a keep-alive session. This session currently serves no purpose. It can be programmed later for file transfers or voice chat... 

## How it works

```text
STUN -> public:port         signaling               STUN -> public:port
    peer A               <link exchange>                peer B
      |                                                   |
      |                                                   |
      +---------------- simultaneous UDP punch -----------+
      |                                                   |
      +---------------- SYN / ACK / ACK ------------------+
      |                                                   |
      +---------------- session (ping/pong) --------------+
```
