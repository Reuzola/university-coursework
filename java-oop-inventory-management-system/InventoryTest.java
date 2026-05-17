import javax.swing.*;
import java.awt.*;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Iterator;

public class InventoryTest extends JFrame {
   
   private ArrayList<Service> serviceList;
   private ArrayList<Order> orderList;
   private JTextArea textArea;

   public InventoryTest() {
      serviceList = new ArrayList<>();
      orderList = new ArrayList<>();

      setTitle("Online Shop Inventory Management System"); // Creating JFrame with name, size and layout
      setSize(900, 600);
      setLocationRelativeTo(null);
      setDefaultCloseOperation(JFrame.EXIT_ON_CLOSE);
      setLayout(new BorderLayout());

      JMenuBar menuBar = new JMenuBar(); // Creating JMenuBar system with JMenu and JMenuItem

      JMenu file = new JMenu("File");
      JMenu inventory = new JMenu("Inventory");
      JMenu customer = new JMenu("Customer");

      JMenuItem exit = new JMenuItem("Exit");
      exit.addActionListener(e -> System.exit(0));

      JMenuItem addService = new JMenuItem("Add Service");
      addService.addActionListener(e -> {
         String input = JOptionPane.showInputDialog(this, "1. Item (Physical/Digital)\n2. Streaming\n3. Food Delivery");
         if(input == null) return;
         try {
            int choice = Integer.parseInt(input); 
            switch(choice) {
               case 1: {
                  String name = JOptionPane.showInputDialog(this, "Enter item name:");
                  if(name == null) return;
                  
                  String inputPrice = JOptionPane.showInputDialog(this, "Enter item price:");
                  if(inputPrice == null) return;
                  double price = Double.parseDouble(inputPrice);

                  String inputQuantity = JOptionPane.showInputDialog(this, "Enter item quantity:");
                  if(inputQuantity == null) return;
                  int quantity = Integer.parseInt(inputQuantity);

                  String providerName = JOptionPane.showInputDialog(this, "Enter provider name:");
                  if(providerName == null) return;

                  String inputCountryCode = JOptionPane.showInputDialog(this, "Enter country code:");
                  if(inputCountryCode == null) return;
                  int countryCode = Integer.parseInt(inputCountryCode);

                  String inputAreaCode = JOptionPane.showInputDialog(this, "Enter area code:");
                  if(inputAreaCode == null) return;
                  int areaCode = Integer.parseInt(inputAreaCode);

                  String inputPhoneNumber = JOptionPane.showInputDialog(this, "Enter phone number:");
                  if(inputPhoneNumber == null) return;
                  int phoneNumber = Integer.parseInt(inputPhoneNumber);

                  Provider provider = new Provider(providerName, countryCode, areaCode, phoneNumber);

                  String itemType = JOptionPane.showInputDialog(this, "Physical or Digital?");
                  if(itemType == null) return;
                  if(itemType.equalsIgnoreCase("physical")) {
                     String inputWidth = JOptionPane.showInputDialog(this, "Enter width:");
                     if(inputWidth == null) return;
                     double width = Double.parseDouble(inputWidth);

                     String inputLength = JOptionPane.showInputDialog(this, "Enter length:");
                     if(inputLength == null) return;
                     double length = Double.parseDouble(inputLength);

                     String inputHeight = JOptionPane.showInputDialog(this, "Enter height:");
                     if(inputHeight == null) return;
                     double height = Double.parseDouble(inputHeight);

                     serviceList.add(new PhysicalItem(name, price, quantity, provider, itemType, width, length, height));
                  } else {
                     String inputDiskSpace = JOptionPane.showInputDialog(this, "Enter disk space:");
                     if(inputDiskSpace == null) return;
                     double diskSpace = Double.parseDouble(inputDiskSpace);

                     serviceList.add(new DigitalItem(name, price, quantity, provider, itemType, diskSpace));
                  }

                  JOptionPane.showMessageDialog(this, itemType + " item added successfully.", "Success", JOptionPane.INFORMATION_MESSAGE);
                  break;
               }
               case 2: {
                  String title = JOptionPane.showInputDialog(this, "Enter title:");
                  if(title == null) return;
                  
                  String category = JOptionPane.showInputDialog(this, "Enter category:");
                  if(category == null) return;

                  String inputCostPerDay = JOptionPane.showInputDialog(this, "Enter cost per day:");
                  if(inputCostPerDay == null) return;
                  double costPerDay = Double.parseDouble(inputCostPerDay);

                  String inputDays = JOptionPane.showInputDialog(this, "Enter days:");
                  if(inputDays == null) return;
                  int days = Integer.parseInt(inputDays);

                  serviceList.add(new Streaming(title, category, costPerDay, days, "Streaming"));
                  JOptionPane.showMessageDialog(this, "Streaming added successfully.", "Success", JOptionPane.INFORMATION_MESSAGE);
                  break;
               }
               case 3: {
                  String foodName = JOptionPane.showInputDialog(this, "Enter food name:");
                  if(foodName == null) return;
                  
                  String restaurantName = JOptionPane.showInputDialog(this, "Enter restaurant name:");
                  if(restaurantName == null) return;

                  String inputMealPrice = JOptionPane.showInputDialog(this, "Enter Meal price:");
                  if(inputMealPrice == null) return;
                  double mealPrice = Double.parseDouble(inputMealPrice);

                  String inputCount = JOptionPane.showInputDialog(this, "Enter count:");
                  if(inputCount == null) return;
                  int count = Integer.parseInt(inputCount);

                  serviceList.add(new FoodDelivery(foodName, restaurantName, mealPrice, count, "FoodDelivery"));
                  JOptionPane.showMessageDialog(this, "Food Delivery added successfully.", "Success", JOptionPane.INFORMATION_MESSAGE);
                  break;
               }
               default: {
                  throw new IllegalArgumentException("Invalid choice");
               }
            }
         } catch(NumberFormatException ex) {
            JOptionPane.showMessageDialog(this, "Invalid input. Please enter a valid number.", "Error", JOptionPane.ERROR_MESSAGE);
         } catch(IllegalArgumentException ex) {
            JOptionPane.showMessageDialog(this, ex.getMessage(), "Error", JOptionPane.ERROR_MESSAGE);
         }
      });

      JMenuItem addAnOrder = new JMenuItem("Add an Order");
      addAnOrder.addActionListener(e -> {
         try {
            String ordName = JOptionPane.showInputDialog(this, "Enter the item name you want to order:");
            if(ordName == null) return;

            boolean found = false;
            Item foundItem = null;
            for (Service service : serviceList) {
               if (service instanceof FoodDelivery) {
                  FoodDelivery fd = (FoodDelivery) service;
                  if(fd.getFoodName().equalsIgnoreCase(ordName)){
                     found = true;
                  }
               } else if (service instanceof Streaming) {                  
                  Streaming str = (Streaming) service;
                  if(str.getTitle().equalsIgnoreCase(ordName)){
                     found = true;
                  }
               } else if (service instanceof Item) {   
                  Item itm = (Item) service;
                  if(itm.getItemName().equalsIgnoreCase(ordName)){
                     found = true;
                     foundItem = itm;
                  }
               }
            }
            if (!found) throw new NoSuchItemException();

            String inputOrdQuantity = JOptionPane.showInputDialog(this, "Enter the item quantity you want to order:");
            if(inputOrdQuantity == null) return;
            int ordQuantity = Integer.parseInt(inputOrdQuantity);
            if (foundItem != null && foundItem.getItemQuantity() < ordQuantity){
               throw new NoSuchItemException();
            }

            String region = JOptionPane.showInputDialog(this, "Enter the region you want to order:");
            if(region == null) return;

            String city = JOptionPane.showInputDialog(this, "Enter the city you want to order:");
            if(city == null) return;

            String postCode = JOptionPane.showInputDialog(this, "Enter the post code you want to order:");
            if(postCode == null) return;

            for (Service service : serviceList) {
               if (service instanceof FoodDelivery) {
                  FoodDelivery fd = (FoodDelivery) service;
                  if(fd.getFoodName().equalsIgnoreCase(ordName)){
                     Order order = new Order(service, ordQuantity, region, city, postCode);
                     orderList.add(order);
                     JOptionPane.showMessageDialog(this, "Order added successfully.", "Success", JOptionPane.INFORMATION_MESSAGE);
                  }
               } else if (service instanceof Streaming) {                  
                  Streaming str = (Streaming) service;
                  if(str.getTitle().equalsIgnoreCase(ordName)){
                     Order order = new Order(service, ordQuantity, region, city, postCode);
                     orderList.add(order);
                     JOptionPane.showMessageDialog(this, "Order added successfully.", "Success", JOptionPane.INFORMATION_MESSAGE);
                  }
               } else if (service instanceof Item) {   
                  Item itm = (Item) service;
                  if(itm.getItemName().equalsIgnoreCase(ordName)){
                     itm.updateQuantity(ordQuantity);
                     Order order = new Order(service, ordQuantity, region, city, postCode);
                     orderList.add(order);
                     JOptionPane.showMessageDialog(this, "Order added successfully.", "Success", JOptionPane.INFORMATION_MESSAGE);
                  }
               }
            }
         } catch(NumberFormatException ex) {
            JOptionPane.showMessageDialog(this, "Invalid input. Please enter a valid number.", "Error", JOptionPane.ERROR_MESSAGE);
         } catch(NoSuchItemException ex) {
            JOptionPane.showMessageDialog(this, ex.getMessage(), "Error", JOptionPane.ERROR_MESSAGE);
         }
      });

      file.add(exit);
      inventory.add(addService);
      customer.add(addAnOrder);

      menuBar.add(file);
      menuBar.add(inventory);
      menuBar.add(customer);
      setJMenuBar(menuBar);

      JButton displayServices = new JButton("Display Services"); // Creating buttons
      displayServices.addActionListener(e -> {
         textArea.setText("");
         for (Service service : serviceList) {
            textArea.append(service.displayServiceInfo());
         }
      });

      JButton displayOrderCosts = new JButton("Display Order Costs");
      displayOrderCosts.addActionListener(e -> {
         Collections.sort(orderList);
         textArea.setText("");
         for (Order order : orderList) {
            Service service = order.getService();
            if (service instanceof FoodDelivery) {
               FoodDelivery fd = (FoodDelivery) service;
               textArea.append("The total cost of " + fd.getFoodName() + " order is: $" + order.calculateOrderCost() + "\n");
            } else if (service instanceof Streaming) {                  
               Streaming str = (Streaming) service;
               textArea.append("The total cost of " + str.getTitle() + " order is: $" + order.calculateOrderCost() + "\n");
            } else if (service instanceof Item) {   
               Item itm = (Item) service;
               textArea.append("The total cost of " + itm.getItemName() + " order is: $" + order.calculateOrderCost() + "\n");
            }
         }
      });

      JButton displayShipFee = new JButton("Display Ship Fee Above a Limit");
      displayShipFee.addActionListener(e -> {
         String inputLimit = JOptionPane.showInputDialog(this, "Enter a limit:");
         if(inputLimit == null) return;

         try {
            int limit = Integer.parseInt(inputLimit);

            textArea.setText("");
            ArrayList<Service> expensiveShippingList = new ArrayList<>();
            Iterator<Service> shipIterator = serviceList.iterator();
            while(shipIterator.hasNext()) {
               Service currentItem = shipIterator.next();
               if(currentItem.calculateShippingFee() > limit){
                  expensiveShippingList.add(currentItem);
               }
            }

            if(expensiveShippingList.isEmpty()) textArea.append("There is no service with a shipping fee over this limit." + "\n");
            else {
               textArea.append("Services with shipping fees over " + limit + ":" + "\n");
               for (Service service : expensiveShippingList) {
                  textArea.append("Service: " + service.getServiceType() + ", Shipping Fee: " + service.calculateShippingFee() + "\n");
               }
            }
         } catch(NumberFormatException ex) {
            JOptionPane.showMessageDialog(this, "Invalid input. Please enter a valid number.", "Error", JOptionPane.ERROR_MESSAGE);
         } 
      });

      JPanel topRow = new JPanel(new GridLayout(1, 2));
      topRow.add(displayServices);
      topRow.add(displayOrderCosts);
      JPanel buttonPanel = new JPanel(new GridLayout(2, 1));
      buttonPanel.add(topRow);
      buttonPanel.add(displayShipFee);
      add(buttonPanel, BorderLayout.NORTH);

      textArea = new JTextArea(20, 50); // Creating Scrollable text area
      textArea.setEditable(false);
      JScrollPane scrollPane = new JScrollPane(textArea);
      add(scrollPane, BorderLayout.CENTER);



      setVisible(true); // Makes frame visible
   }

   public static void main(String[] args) {
      new InventoryTest();
   }
}
